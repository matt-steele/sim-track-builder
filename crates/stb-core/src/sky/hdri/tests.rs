//! Unit tests for the parent module.
use std::path::PathBuf;

use super::*;

/// A sun due south, 30 degrees up.
const SOUTH: SunPosition = SunPosition {
    elevation_deg: 30.0,
    azimuth_deg: 180.0,
};

/// The folder of the bundled files on disk.
fn sky_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../godot/assets/skies")
}

/// The file name at the end of a project path.
fn name_of(sky: HdriSky) -> &'static str {
    sky.file().rsplit('/').next().unwrap()
}

#[test]
fn ids_round_trip_and_unknown_ids_are_refused() {
    for sky in HdriSky::ALL {
        assert_eq!(HdriSky::from_id(sky.id()), Some(sky));
        assert!(!sky.label().is_empty());
    }
    assert_eq!(HdriSky::from_id("moonlight"), None);
}

#[test]
fn saved_names_match_the_ids() {
    for sky in HdriSky::ALL {
        let text = serde_json::to_string(&sky).unwrap();
        assert_eq!(text, format!("\"{}\"", sky.id()));
        assert_eq!(serde_json::from_str::<HdriSky>(&text).unwrap(), sky);
    }
}

#[test]
fn every_file_is_bundled_with_a_licence_row() {
    let sources = std::fs::read_to_string(sky_dir().join("SOURCES.md")).unwrap();
    for sky in HdriSky::ALL {
        let path = sky_dir().join(name_of(sky));
        assert!(path.is_file(), "{} is missing", path.display());
        let row = sources
            .lines()
            .find(|l| l.contains(&format!("`{}`", name_of(sky))))
            .unwrap_or_else(|| panic!("no SOURCES.md row for {}", name_of(sky)));
        assert!(row.contains("CC0 1.0"), "{row}");
        assert!(row.contains(&format!("`{}`", sky.id())), "{row}");
        let bytes = std::fs::metadata(&path).unwrap().len();
        assert!(row.contains(&bytes.to_string()), "size of {row}");
    }
}

#[test]
fn the_bundled_files_fit_the_budget() {
    let total: u64 = HdriSky::ALL
        .iter()
        .map(|s| {
            std::fs::metadata(sky_dir().join(name_of(*s)))
                .unwrap()
                .len()
        })
        .sum();
    assert!(total <= SKY_BUDGET_BYTES, "{total} bytes");
}

#[test]
fn sun_and_cloud_facts_are_in_range() {
    for sky in HdriSky::ALL {
        assert!((0.0..=1.0).contains(&sky.cloud_cover()));
        assert!(sky.horizon_colour().iter().all(|c| (0.0..=1.0).contains(c)));
        if let Some(sun) = sky.baked_sun() {
            assert!((0.0..360.0).contains(&sun.azimuth_deg));
            assert!((0.0..90.0).contains(&sun.elevation_deg));
        }
    }
    assert!(HdriSky::Overcast.baked_sun().is_none());
}

#[test]
fn the_photo_turns_so_its_sun_lands_on_the_tracks_sun() {
    let sky = HdriSky::ClearNoon;
    let baked = sky.baked_sun().unwrap().azimuth_deg;
    let look = sky.look(SOUTH, 0.0);
    assert!((look.yaw_deg + baked - 180.0).abs() < 1e-9);
    // Turning true north turns the photo with it, and the turn wraps into a full circle.
    let turned = sky.look(SOUTH, 90.0);
    assert!((turned.yaw_deg - (look.yaw_deg + 90.0)).abs() < 1e-9);
    assert!((0.0..360.0).contains(&sky.look(SOUTH, -179.0).yaw_deg));
    assert_eq!((look.id, look.file), (sky.id(), sky.file()));
}

#[test]
fn a_sunless_sky_turns_by_the_north_offset_alone() {
    let look = HdriSky::Overcast.look(SOUTH, 20.0);
    assert!((look.yaw_deg - 20.0).abs() < 1e-9);
}

#[test]
fn the_rig_takes_the_photos_sun_height_and_cloud() {
    let high = HdriSky::ClearNoon.rig(SOUTH, 0.0, 0.1);
    let low = HdriSky::Sunset.rig(SOUTH, 0.0, 0.1);
    assert!(high.sun_energy > low.sun_energy);
    assert!(high.to_sun[1] > low.to_sun[1]);
    assert_eq!(high.cloud_cover, HdriSky::ClearNoon.cloud_cover());
    assert_eq!(high.sun_disc, 0.0);
    assert_eq!(high.horizon, HdriSky::ClearNoon.horizon_colour());
    assert_eq!(high.hdri.unwrap().id, "clearNoon");
}

#[test]
fn an_overcast_photo_has_no_direct_sun_even_at_night() {
    let night = SunPosition {
        elevation_deg: -30.0,
        azimuth_deg: 0.0,
    };
    let rig = HdriSky::Overcast.rig(night, 0.0, 0.0);
    assert!(rig.overcast > 0.99);
    assert!(rig.sun_energy < 0.2);
    assert!(rig.ambient_energy > 0.5, "the day light stays");
}
