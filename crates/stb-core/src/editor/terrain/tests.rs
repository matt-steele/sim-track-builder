//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{Editor, FileMeta, open_file};
use crate::ground::{DEFAULT_RADIUS_M, MAX_TERRAIN_POINTS};
use crate::pit::test_support::{ids, stadium_spec};

/// The stadium document with no terrain points.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// A terrain point `id` at world (`x`, `z`), 5 m high with the default radius.
fn hill(id: &str, x: f64, z: f64) -> TerrainPoint {
    TerrainPoint {
        id: id.to_owned(),
        x,
        z,
        height_m: 5.0,
        radius_m: DEFAULT_RADIUS_M,
    }
}

#[test]
fn take_terrain_reads_good_points_and_leaves_bad_ones_as_extras() {
    // A good list moves out of the extras.
    let mut extras = Map::new();
    extras.insert(TERRAIN_FIELD.to_owned(), json!([hill("t1", 1.0, 2.0)]));
    assert_eq!(take_terrain(&mut extras), vec![hill("t1", 1.0, 2.0)]);
    assert!(!extras.contains_key(TERRAIN_FIELD));
    // No field: nothing.
    assert!(take_terrain(&mut Map::new()).is_empty());
    // Unreadable, or failing the checks: kept as read.
    for bad in [
        json!("hills"),
        json!([hill("t1", 0.0, 0.0), hill("t1", 9.0, 9.0)]),
    ] {
        let mut extras = Map::new();
        extras.insert(TERRAIN_FIELD.to_owned(), bad.clone());
        assert!(take_terrain(&mut extras).is_empty());
        assert_eq!(extras[TERRAIN_FIELD], bad);
    }
}

#[test]
fn set_terrain_points_checks_the_whole_list() {
    let mut doc = document();
    assert!(doc.terrain_points().is_empty());
    let twice = vec![hill("t1", 0.0, 0.0), hill("t1", 1.0, 1.0)];
    assert!(doc.set_terrain_points(twice).is_err());
    assert!(doc.terrain_points().is_empty());
    doc.set_terrain_points(vec![hill("t1", 0.0, 0.0)]).unwrap();
    assert_eq!(doc.terrain_points(), &[hill("t1", 0.0, 0.0)]);
}

#[test]
fn points_survive_saving_and_reopening() {
    // Two points round trip through a file.
    let mut doc = document();
    doc.set_terrain_points(vec![hill("t1", 75.0, -150.0), hill("t4", -10.0, 3.5)])
        .unwrap();
    let text = doc.to_file_text("Hills", "2026-12-15T00:00:00Z");
    let back = open_file(&text).unwrap();
    assert_eq!(back.terrain_points(), doc.terrain_points());
    // With none, the field is left out.
    let mut save = Map::new();
    document().write_terrain(&mut save);
    assert!(!save.contains_key(TERRAIN_FIELD));
}

#[test]
fn add_gives_fresh_ids_and_refuses_bad_values() {
    // Ids count up past the largest in use.
    let mut doc = document();
    doc.set_terrain_points(vec![hill("t7", 0.0, 0.0), hill("peak", 5.0, 5.0)])
        .unwrap();
    let id = doc.add_terrain_point(10.0, 20.0, 3.0, 50.0).unwrap();
    assert_eq!(id, "t8");
    assert_eq!(doc.terrain_points()[2].radius_m, 50.0);
    // A bad radius changes nothing.
    assert!(doc.add_terrain_point(0.0, 0.0, 3.0, 0.5).is_err());
    assert_eq!(doc.terrain_points().len(), 3);
    // The count limit applies.
    let mut full = document();
    let many = (0..MAX_TERRAIN_POINTS)
        .map(|i| hill(&format!("t{}", i + 1), 0.0, 0.0))
        .collect();
    full.set_terrain_points(many).unwrap();
    let err = full.add_terrain_point(0.0, 0.0, 1.0, 40.0).unwrap_err();
    assert!(err.to_string().contains("256"));
}

#[test]
fn move_raise_and_resize_change_one_point_or_nothing() {
    let mut doc = document();
    doc.set_terrain_points(vec![hill("t1", 0.0, 0.0), hill("t2", 9.0, 9.0)])
        .unwrap();
    doc.move_terrain_point("t1", 4.0, -6.0).unwrap();
    doc.set_terrain_height("t1", -2.5).unwrap();
    doc.set_terrain_radius("t1", 80.0).unwrap();
    let p = &doc.terrain_points()[0];
    assert_eq!((p.x, p.z, p.height_m, p.radius_m), (4.0, -6.0, -2.5, 80.0));
    assert_eq!(doc.terrain_points()[1], hill("t2", 9.0, 9.0));
    // Bad values and unknown ids are refused without change.
    let before = doc.clone();
    assert!(doc.move_terrain_point("t1", f64::NAN, 0.0).is_err());
    assert!(doc.set_terrain_height("t1", 1e6).is_err());
    assert!(doc.set_terrain_radius("t1", 1.0).is_err());
    let err = doc.set_terrain_height("t9", 1.0).unwrap_err();
    assert!(err.to_string().contains("t9"));
    assert_eq!(doc, before);
}

#[test]
fn remove_drops_the_point_or_reports_an_unknown_id() {
    let mut doc = document();
    doc.set_terrain_points(vec![hill("t1", 0.0, 0.0), hill("t2", 9.0, 9.0)])
        .unwrap();
    doc.remove_terrain_point("t1").unwrap();
    assert_eq!(doc.terrain_points(), &[hill("t2", 9.0, 9.0)]);
    assert!(doc.remove_terrain_point("t1").is_err());
}

#[test]
fn reversing_or_removing_elements_leaves_points_alone() {
    // Terrain points are world positions, not track-relative.
    let mut ed = Editor::default();
    let mut doc = document();
    doc.set_terrain_points(vec![hill("t1", 30.0, 40.0)])
        .unwrap();
    ed.open(doc, 0).unwrap();
    ed.reverse_direction(0).unwrap();
    ed.remove(2, 10_000).unwrap();
    assert_eq!(ed.document().terrain_points(), &[hill("t1", 30.0, 40.0)]);
}
