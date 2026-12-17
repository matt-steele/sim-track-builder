//! Unit tests for the road bridge setting.
use serde_json::json;

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::pit::test_support::{ids, stadium_spec};

/// The stadium document with the default settings.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

#[test]
fn the_fields_list_every_setting_with_its_value_and_range() {
    let fields = road_bridge_fields(&Bridge::default());
    let names: Vec<&str> = fields.iter().map(|f| f.name).collect();
    assert_eq!(
        names,
        [
            "deckThicknessM",
            "parapetHeightM",
            "abutmentM",
            "pierSpacingM",
            "pierWidthM"
        ]
    );
    assert_eq!(fields[0].value, json!(Bridge::default().deck_thickness_m));
    assert!(matches!(
        fields[2].control,
        Control::Slider { min, max, .. } if min.abs() < 1e-9 && (max - 10.0).abs() < 1e-9
    ));
}

#[test]
fn a_setting_is_checked_and_set_by_its_name() {
    let mut doc = document();
    assert_eq!(doc.road_bridge(), Bridge::default());
    doc.set_road_bridge_field("pierSpacingM", 12.0).unwrap();
    doc.set_road_bridge_field("deckThicknessM", 0.0).unwrap();
    assert!((doc.road_bridge().pier_spacing_m - 12.0).abs() < 1e-9);
    assert!(doc.road_bridge().deck_thickness_m.abs() < 1e-9);
    // Unknown names and out-of-range sizes are refused and change nothing.
    let before = doc.road_bridge();
    assert!(doc.set_road_bridge_field("colour", 1.0).is_err());
    let error = doc.set_road_bridge_field("pierWidthM", 99.0).unwrap_err();
    assert!(error.to_string().contains("Pier width"));
    assert_eq!(doc.road_bridge(), before);
}

#[test]
fn take_reads_a_bridge_in_range_and_leaves_anything_else_as_an_extra() {
    let mut extras = Map::new();
    extras.insert(ROAD_BRIDGE_FIELD.to_owned(), json!({"pierSpacingM": 20.0}));
    let bridge = take_road_bridge(&mut extras);
    assert!((bridge.pier_spacing_m - 20.0).abs() < 1e-9);
    assert!(!extras.contains_key(ROAD_BRIDGE_FIELD));
    assert_eq!(take_road_bridge(&mut Map::new()), Bridge::default());
    // A size out of range, or not a bridge at all, stays where it was.
    for bad in [json!({"abutmentM": 50.0}), json!("wide")] {
        let mut extras = Map::new();
        extras.insert(ROAD_BRIDGE_FIELD.to_owned(), bad.clone());
        assert_eq!(take_road_bridge(&mut extras), Bridge::default());
        assert_eq!(extras[ROAD_BRIDGE_FIELD], bad);
    }
}

#[test]
fn only_a_changed_bridge_saves_the_field_and_it_opens_again() {
    let mut save = Map::new();
    document().write_road_bridge(&mut save);
    assert!(save.is_empty());
    let mut doc = document();
    doc.set_road_bridge_field("pierSpacingM", 8.0).unwrap();
    let text = doc.to_file_text("t", "2026-12-16T00:00:00Z");
    assert!((open_file(&text).unwrap().road_bridge().pier_spacing_m - 8.0).abs() < 1e-9);
}

#[test]
fn a_change_is_one_undo_step_and_changes_no_layout() {
    let mut ed = Editor::default();
    ed.open(document(), 0).unwrap();
    let samples = ed.layout().samples.clone();
    ed.set_road_bridge_field("pierSpacingM", 6.0, 1_000)
        .unwrap();
    ed.set_road_bridge_field("pierSpacingM", 9.0, 1_100)
        .unwrap();
    assert!((ed.document().road_bridge().pier_spacing_m - 9.0).abs() < 1e-9);
    assert_eq!(ed.layout().samples, samples);
    assert!(ed.undo());
    assert_eq!(ed.document().road_bridge(), Bridge::default());
    assert!(ed.set_road_bridge_field("nope", 1.0, 2_000).is_err());
}
