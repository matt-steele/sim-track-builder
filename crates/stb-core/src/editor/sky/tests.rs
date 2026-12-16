//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::pit::test_support::{ids, stadium_spec};
use crate::sky::{GeoPoint, Weather};

/// The stadium document with the default settings.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// Laguna Seca under overcast.
fn laguna() -> SkySettings {
    SkySettings {
        location: Some(GeoPoint {
            latitude_deg: 36.584,
            longitude_deg: -121.753,
        }),
        utc_offset_h: -8.0,
        ..SkySettings::default().with_weather(Weather::Overcast)
    }
}

#[test]
fn take_sky_reads_good_settings_and_leaves_bad_ones_as_extras() {
    let mut extras = Map::new();
    extras.insert(SKY_FIELD.to_owned(), json!(laguna()));
    assert_eq!(take_sky(&mut extras), laguna());
    assert!(!extras.contains_key(SKY_FIELD));
    assert_eq!(take_sky(&mut Map::new()), SkySettings::default());
    for bad in [json!("sunny"), json!({"timeH": 30.0})] {
        let mut extras = Map::new();
        extras.insert(SKY_FIELD.to_owned(), bad.clone());
        assert_eq!(take_sky(&mut extras), SkySettings::default());
        assert_eq!(extras[SKY_FIELD], bad);
    }
}

#[test]
fn set_sky_refuses_bad_settings_and_changes_nothing() {
    let mut doc = document();
    assert_eq!(doc.sky(), SkySettings::default());
    doc.set_sky(laguna()).unwrap();
    assert_eq!(doc.sky(), laguna());
    let bad = SkySettings {
        haze: f64::NAN,
        ..laguna()
    };
    assert!(doc.set_sky(bad).is_err());
    assert_eq!(doc.sky(), laguna());
}

#[test]
fn only_changed_settings_are_saved_and_they_open_again() {
    let mut save = Map::new();
    document().write_sky(&mut save);
    assert!(save.is_empty());
    let mut doc = document();
    doc.set_sky(laguna()).unwrap();
    let text = doc.to_file_text("t", "2026-12-16T00:00:00Z");
    assert_eq!(open_file(&text).unwrap().sky(), laguna());
}

#[test]
fn with_sky_puts_the_settings_in_the_export_spec() {
    let mut doc = document();
    doc.set_sky(laguna()).unwrap();
    assert_eq!(doc.with_sky(ExportSpec::new("t")).sky, laguna());
}

#[test]
fn one_drag_is_one_undo_step() {
    let mut ed = Editor::default();
    ed.open(document(), 0).unwrap();
    let samples = ed.layout().samples.clone();
    ed.set_sky(
        SkySettings {
            time_h: 9.0,
            ..laguna()
        },
        1_000,
    )
    .unwrap();
    ed.set_sky(laguna(), 1_100).unwrap();
    assert_eq!(ed.document().sky(), laguna());
    assert_eq!(ed.layout().samples, samples);
    assert!(ed.undo());
    assert_eq!(ed.document().sky(), SkySettings::default());
    assert!(
        ed.set_sky(
            SkySettings {
                cloud_cover: 2.0,
                ..laguna()
            },
            3_000
        )
        .is_err()
    );
}
