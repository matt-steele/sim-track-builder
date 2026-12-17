//! Unit tests for the road tunnel setting.
use serde_json::json;

use super::*;
use crate::editor::{Editor, FileMeta, open_file};
use crate::pit::test_support::{ids, stadium_spec};

/// The stadium document with the default settings.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

#[test]
fn the_fields_list_every_setting_with_its_value_and_range() {
    let fields = road_tunnel_fields(&Tunnel::default());
    let names: Vec<&str> = fields.iter().map(|f| f.name).collect();
    assert_eq!(names, ["tunnelWallM", "tunnelRoofM", "tunnelSideGapM"]);
    assert_eq!(fields[1].value, json!(Tunnel::default().roof_thickness_m));
    assert!(matches!(
        fields[0].control,
        Control::Slider { min, max, .. } if min.abs() < 1e-9 && (max - 2.0).abs() < 1e-9
    ));
    assert!(is_tunnel_field("tunnelRoofM") && !is_tunnel_field("pierWidthM"));
}

#[test]
fn a_setting_is_checked_and_set_by_its_name() {
    let mut doc = document();
    assert!(!doc.road_tunnel().is_built());
    doc.set_road_tunnel_field("tunnelWallM", 0.6).unwrap();
    doc.set_road_tunnel_field("tunnelRoofM", 0.8).unwrap();
    doc.set_road_tunnel_field("tunnelSideGapM", 1.0).unwrap();
    let tunnel = doc.road_tunnel();
    assert!(tunnel.is_built());
    assert!((tunnel.roof_thickness_m - 0.8).abs() < 1e-9);
    assert!((tunnel.side_gap_m - 1.0).abs() < 1e-9);
    // Unknown names and out-of-range sizes are refused and change nothing.
    assert!(doc.set_road_tunnel_field("colour", 1.0).is_err());
    let error = doc.set_road_tunnel_field("tunnelRoofM", 0.0).unwrap_err();
    assert!(error.to_string().contains("roof"));
    assert_eq!(doc.road_tunnel(), tunnel);
}

#[test]
fn take_reads_a_tunnel_in_range_and_leaves_anything_else_as_an_extra() {
    let mut extras = Map::new();
    extras.insert(ROAD_TUNNEL_FIELD.to_owned(), json!({"wallThicknessM": 0.7}));
    let tunnel = take_road_tunnel(&mut extras);
    assert!((tunnel.wall_thickness_m - 0.7).abs() < 1e-9);
    assert!(!extras.contains_key(ROAD_TUNNEL_FIELD));
    assert_eq!(take_road_tunnel(&mut Map::new()), Tunnel::default());
    for bad in [json!({"roofThicknessM": 50.0}), json!("wide")] {
        let mut extras = Map::new();
        extras.insert(ROAD_TUNNEL_FIELD.to_owned(), bad.clone());
        assert_eq!(take_road_tunnel(&mut extras), Tunnel::default());
        assert_eq!(extras[ROAD_TUNNEL_FIELD], bad);
    }
}

#[test]
fn only_a_changed_tunnel_saves_the_field_and_it_opens_again() {
    let mut save = Map::new();
    document().write_road_tunnel(&mut save);
    assert!(save.is_empty());
    let mut doc = document();
    doc.set_road_tunnel_field("tunnelWallM", 0.9).unwrap();
    let text = doc.to_file_text("t", "2026-12-17T00:00:00Z");
    assert!((open_file(&text).unwrap().road_tunnel().wall_thickness_m - 0.9).abs() < 1e-9);
}

#[test]
fn a_tunnel_setting_is_one_undo_step_through_the_bridge_call() {
    let mut ed = Editor::default();
    ed.open(document(), 0).unwrap();
    ed.set_road_bridge_field("tunnelWallM", 0.5, 1_000).unwrap();
    ed.set_road_bridge_field("tunnelWallM", 0.7, 1_100).unwrap();
    assert!((ed.document().road_tunnel().wall_thickness_m - 0.7).abs() < 1e-9);
    assert!(ed.undo());
    assert_eq!(ed.document().road_tunnel(), Tunnel::default());
    assert_eq!(ed.document().road_bridge(), crate::pit::Bridge::default());
}

#[test]
fn the_bridge_and_tunnel_are_read_together() {
    let mut doc = document();
    doc.set_road_tunnel_field("tunnelWallM", 0.6).unwrap();
    assert_eq!(doc.road_structure(), (doc.road_bridge(), doc.road_tunnel()));
}
