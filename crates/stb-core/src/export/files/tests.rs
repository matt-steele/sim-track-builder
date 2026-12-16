//! Unit tests for building track files.

use super::*;
use crate::texture::Image;
use crate::track::{CentrelineSource, OvalSpec};

/// A small oval so the tests stay quick.
fn line() -> Centreline {
    OvalSpec {
        straight_m: 500.0,
        radius_m: 80.0,
        ..OvalSpec::default()
    }
    .centreline()
    .unwrap()
}

/// A spec with small textures.
fn spec() -> ExportSpec {
    ExportSpec {
        texture_side: 16,
        ..ExportSpec::new("testoval")
    }
}

#[test]
fn writes_the_ai_line_from_its_own_frames() {
    // A wider oval's frames stand in for a racing line: the AI file follows them, not the road.
    let road = line();
    let ai = OvalSpec {
        straight_m: 500.0,
        radius_m: 80.0,
        width_m: 20.0,
        ..OvalSpec::default()
    }
    .centreline()
    .unwrap();
    let files = build_track_files_with_ai(&road, &ai, &spec()).unwrap();
    let points = crate::acdata::read_fast_lane(files.get("ai/fast_lane.ai").unwrap()).unwrap();
    let own =
        crate::acdata::read_fast_lane(&crate::acdata::write_fast_lane(&ai, &spec().ai).unwrap())
            .unwrap();
    assert_eq!(points, own);
}

#[test]
fn builds_every_file_of_the_folder() {
    let files = build_track_files(&line(), &spec()).unwrap();
    assert_eq!(files.id, "testoval");
    for path in [
        "testoval.kn5",
        "models.ini",
        "data/surfaces.ini",
        "data/map.ini",
        "ai/fast_lane.ai",
        "ui/ui_track.json",
        "ui/outline.png",
        "ui/preview.png",
        "map.png",
    ] {
        assert!(files.get(path).is_some_and(|b| !b.is_empty()), "{path}");
    }
    assert!(files.get("nothing").is_none());
}

#[test]
fn text_files_name_the_track() {
    let files = build_track_files(&line(), &spec()).unwrap();
    let models = String::from_utf8(files.get("models.ini").unwrap().to_vec()).unwrap();
    assert!(models.contains("testoval.kn5"));
    let ui = String::from_utf8(files.get("ui/ui_track.json").unwrap().to_vec()).unwrap();
    assert!(ui.contains("testoval") && ui.contains("circuit"));
}

#[test]
fn ui_images_have_the_mugello_sizes() {
    let files = build_track_files(&line(), &spec()).unwrap();
    let size = |path: &str| {
        let img = crate::texture::decode_png(files.get(path).unwrap()).unwrap();
        (img.width(), img.height())
    };
    assert_eq!(size("ui/outline.png"), OUTLINE_SIZE);
    assert_eq!(size("ui/preview.png"), PREVIEW_SIZE);
}

#[test]
fn run_direction_follows_the_turn() {
    let run_of = |turn| {
        let l = OvalSpec {
            turn,
            ..OvalSpec::default()
        }
        .centreline()
        .unwrap();
        let files = build_track_files(&l, &spec()).unwrap();
        String::from_utf8(files.get("ui/ui_track.json").unwrap().to_vec()).unwrap()
    };
    let (a, b) = (
        run_of(crate::track::Turn::Left),
        run_of(crate::track::Turn::Right),
    );
    // Exactly one of the two laps runs anticlockwise.
    assert_ne!(a.contains("anticlockwise"), b.contains("anticlockwise"));
}

#[test]
fn refuses_out_of_range_texture_sizes() {
    for side in [0, MIN_TEXTURE_SIDE - 1, MAX_TEXTURE_SIDE + 1] {
        let bad = ExportSpec {
            texture_side: side,
            ..spec()
        };
        assert!(matches!(
            build_track_files(&line(), &bad),
            Err(ExportError::BadSetting(_))
        ));
    }
}

#[test]
fn checked_side_keeps_the_sides_the_encoder_can_make() {
    for side in [MIN_TEXTURE_SIDE, DEFAULT_TEXTURE_SIDE, MAX_TEXTURE_SIDE] {
        let good = ExportSpec {
            texture_side: side,
            // No budget limit here: this test is about the sides the encoder can make.
            texture_budget_bytes: u64::MAX,
            ..spec()
        };
        assert_eq!(checked_side(&good).unwrap(), side);
    }
    let bad = ExportSpec {
        texture_side: MAX_TEXTURE_SIDE + 1,
        ..spec()
    };
    assert!(matches!(
        checked_side(&bad),
        Err(ExportError::BadSetting(_))
    ));
}

#[test]
fn road_textures_refuse_out_of_range_sizes() {
    let bad = ExportSpec {
        texture_side: 0,
        ..spec()
    };
    assert!(matches!(
        road_textures(&line(), &line(), &bad),
        Err(ExportError::BadSetting(_))
    ));
}

#[test]
fn files_built_from_made_ahead_textures_match_the_one_step_build() {
    // The editor makes the road textures on another thread first: the folder is the same.
    let (road, spec) = (line(), spec());
    let made = road_textures(&road, &road, &spec).unwrap();
    let ahead = build_track_files_with_macro(&road, &road, &spec, made).unwrap();
    let whole = build_track_files_with_ai(&road, &road, &spec).unwrap();
    assert_eq!(ahead.files, whole.files);
}

#[test]
fn files_with_a_made_macro_refuse_out_of_range_sizes() {
    let made = road_textures(&line(), &line(), &spec()).unwrap();
    let bad = ExportSpec {
        texture_side: MAX_TEXTURE_SIDE + 1,
        ..spec()
    };
    assert!(matches!(
        build_track_files_with_macro(&line(), &line(), &bad, made),
        Err(ExportError::BadSetting(_))
    ));
}

#[test]
fn bad_scene_settings_surface_as_scene_errors() {
    let bad = ExportSpec::new("bad name!");
    let bad = ExportSpec {
        texture_side: 16,
        ..bad
    };
    assert!(matches!(
        build_track_files(&line(), &bad),
        Err(ExportError::Scene(_))
    ));
}

/// A value from a `map.ini` text.
fn map_value(files: &TrackFiles, key: &str) -> f64 {
    let text = String::from_utf8(files.get("data/map.ini").unwrap().to_vec()).unwrap();
    let prefix = format!("{key}=");
    text.lines()
        .find_map(|l| l.strip_prefix(&prefix))
        .unwrap()
        .trim()
        .parse()
        .unwrap()
}

#[test]
fn map_ini_uses_metres_per_pixel_and_metre_offsets() {
    // A big oval is scaled down to fit the map, so scale and offsets differ from 1 px/m.
    let big = OvalSpec {
        straight_m: 6000.0,
        radius_m: 1500.0,
        ..OvalSpec::default()
    }
    .centreline()
    .unwrap();
    let files = build_track_files(&big, &spec()).unwrap();
    let scale = map_value(&files, "SCALE_FACTOR");
    assert!(scale > 1.0, "{scale}");
    // The track's low corner lands on the margin: pixel = (world + offset) / scale.
    let bounds = crate::export::Bounds::of(&big);
    let margin = map_value(&files, "MARGIN");
    let x = (bounds.min_x + map_value(&files, "X_OFFSET")) / scale;
    let z = (bounds.min_z + map_value(&files, "Z_OFFSET")) / scale;
    assert!(
        (x - margin).abs() < 1e-6 && (z - margin).abs() < 1e-6,
        "{x} {z}"
    );
    // The image fits the declared maximum.
    assert!(map_value(&files, "WIDTH") <= map_value(&files, "MAX_SIZE") + 1.0);
}

#[test]
fn writes_the_sun_and_geotags_from_the_sky_settings() {
    // With no place set: the sun's path is written, the geotags are not.
    let plain = build_track_files(&line(), &spec()).unwrap();
    let lighting = String::from_utf8(plain.get(LIGHTING_INI).unwrap().to_vec()).unwrap();
    assert!(lighting.starts_with("[LIGHTING]\r\nSUN_PITCH_ANGLE="));
    assert!(!String::from_utf8_lossy(plain.get(UI_JSON).unwrap()).contains("geotags"));
    // With Laguna Seca set, both follow it.
    let sky = SkySettings {
        location: Some(crate::sky::GeoPoint {
            latitude_deg: 36.584,
            longitude_deg: -121.753,
        }),
        ..SkySettings::default()
    };
    let files = build_track_files(&line(), &ExportSpec { sky, ..spec() }).unwrap();
    let ui = String::from_utf8_lossy(files.get(UI_JSON).unwrap()).into_owned();
    assert!(ui.contains("\"geotags\": [\"36.5840 N\", \"121.7530 W\"]"));
    let lighting = String::from_utf8(files.get(LIGHTING_INI).unwrap().to_vec()).unwrap();
    assert!(lighting.contains("SUN_PITCH_ANGLE=13\r\n"));
}

#[test]
fn a_side_over_the_budget_is_stepped_down() {
    // A zero budget leaves only the smallest side, so the textures are tiny.
    let tight = ExportSpec {
        texture_side: 64,
        texture_budget_bytes: 0,
        ..ExportSpec::new("testoval")
    };
    assert_eq!(checked_side(&tight).unwrap(), MIN_TEXTURE_SIDE);
    // The default budget leaves a small side alone.
    assert_eq!(checked_side(&spec()).unwrap(), 16);
}

#[test]
fn the_ground_material_changes_the_land_textures_but_not_the_size() {
    // The same track on lawn and on dry dirt: the .kn5 differs (the land's detail) yet
    // has the same length, since the formats and sides are the same (budget, T-201).
    let kn5 = |ground_material| {
        let files = build_track_files(
            &line(),
            &ExportSpec {
                ground_material,
                ..spec()
            },
        )
        .unwrap();
        files.get("testoval.kn5").unwrap().to_vec()
    };
    let (lawn, dirt, scrub) = (
        kn5(GroundMaterial::Lawn),
        kn5(GroundMaterial::DryDirt),
        kn5(GroundMaterial::Scrub),
    );
    assert_ne!(lawn, dirt);
    assert_ne!(dirt, scrub);
    assert_eq!(lawn.len(), dirt.len());
    assert_eq!(dirt.len(), scrub.len());
}

#[test]
fn a_site_photo_gives_the_land_a_macro_of_its_own() {
    // The same track with and without a photo on the land: only the photo's export has
    // the bigger land macro, so its .kn5 is longer.
    let photo = {
        let image = Image::new(4, 4, [90, 120, 60, 255].repeat(16)).unwrap();
        let mut placement = crate::photo::Placement::starting("img-x", 1.0, None).unwrap();
        placement.width_m = 4000.0;
        crate::site_photo::SitePhoto::new(std::sync::Arc::new(image), &placement)
    };
    let kn5 = |land_photo| {
        let spec = ExportSpec {
            ground_material: GroundMaterial::SitePhoto,
            land_photo,
            ..spec()
        };
        build_track_files(&line(), &spec)
            .unwrap()
            .get("testoval.kn5")
            .unwrap()
            .to_vec()
    };
    let (plain, photographed) = (kn5(None), kn5(Some(photo)));
    assert!(photographed.len() > plain.len());
}
