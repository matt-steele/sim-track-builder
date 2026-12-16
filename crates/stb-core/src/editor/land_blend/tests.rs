//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::pit::test_support::{ids, stadium_spec};

/// The stadium document with the default settings.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// Settings a little off the defaults.
fn gentle() -> LandBlend {
    LandBlend {
        width_m: 40.0,
        max_slope: 0.3,
        gap_fill_m: 80.0,
    }
}

#[test]
fn take_land_blend_reads_good_settings_and_leaves_bad_ones_as_extras() {
    let mut extras = Map::new();
    extras.insert(LAND_BLEND_FIELD.to_owned(), json!(gentle()));
    assert_eq!(take_land_blend(&mut extras), gentle());
    assert!(!extras.contains_key(LAND_BLEND_FIELD));
    assert_eq!(take_land_blend(&mut Map::new()), LandBlend::default());
    for bad in [
        json!("soft"),
        json!({"widthM": 1.0, "maxSlope": 0.6, "gapFillM": 50.0}),
    ] {
        let mut extras = Map::new();
        extras.insert(LAND_BLEND_FIELD.to_owned(), bad.clone());
        assert_eq!(take_land_blend(&mut extras), LandBlend::default());
        assert_eq!(extras[LAND_BLEND_FIELD], bad);
    }
}

#[test]
fn set_land_blend_refuses_bad_settings_and_changes_nothing() {
    let mut doc = document();
    assert_eq!(doc.land_blend(), LandBlend::default());
    doc.set_land_blend(gentle()).unwrap();
    assert_eq!(doc.land_blend(), gentle());
    let bad = LandBlend {
        width_m: f64::NAN,
        ..gentle()
    };
    assert!(doc.set_land_blend(bad).is_err());
    assert_eq!(doc.land_blend(), gentle());
}

#[test]
fn only_changed_settings_are_saved_and_they_open_again() {
    let mut save = Map::new();
    document().write_land_blend(&mut save);
    assert!(save.is_empty());
    let mut doc = document();
    doc.set_land_blend(gentle()).unwrap();
    let text = doc.to_file_text("t", "2026-12-16T00:00:00Z");
    let back = open_file(&text).unwrap();
    assert_eq!(back.land_blend(), gentle());
}

#[test]
fn one_drag_is_one_undo_step() {
    let mut ed = Editor::default();
    ed.open(document(), 0).unwrap();
    let samples = ed.layout().samples.clone();
    ed.set_land_blend(
        LandBlend {
            width_m: 30.0,
            ..LandBlend::default()
        },
        1_000,
    )
    .unwrap();
    ed.set_land_blend(gentle(), 1_100).unwrap();
    assert_eq!(ed.document().land_blend(), gentle());
    assert_eq!(ed.layout().samples, samples);
    assert!(ed.undo());
    assert_eq!(ed.document().land_blend(), LandBlend::default());
    assert!(
        ed.set_land_blend(
            LandBlend {
                max_slope: 9.0,
                ..gentle()
            },
            3_000
        )
        .is_err()
    );
}
