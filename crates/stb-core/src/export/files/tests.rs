//! Unit tests for building track files.

use super::*;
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
