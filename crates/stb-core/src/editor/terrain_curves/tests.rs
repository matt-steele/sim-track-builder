//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{Editor, FileMeta, open_file};
use crate::ground::{DEFAULT_CURVE_FALLOFF_M, DEFAULT_TOP_WIDTH_M, MAX_TERRAIN_CURVES};
use crate::pit::test_support::{ids, stadium_spec};

/// The stadium document with no terrain curves.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// A curve point at world (`x`, `z`) raised `height_m`.
fn at(x: f64, z: f64, height_m: f64) -> CurvePoint {
    CurvePoint { x, z, height_m }
}

/// Curve `id` through `points` with the default widths.
fn ridge(id: &str, points: &[CurvePoint]) -> TerrainCurve {
    TerrainCurve {
        id: id.to_owned(),
        points: points.to_vec(),
        top_width_m: DEFAULT_TOP_WIDTH_M,
        falloff_m: DEFAULT_CURVE_FALLOFF_M,
    }
}

/// A document holding curve `c1` from (0, 0) 2 m high to (50, 0) 6 m high.
fn with_ridge() -> Document {
    let mut doc = document();
    let points = [at(0.0, 0.0, 2.0), at(50.0, 0.0, 6.0)];
    doc.set_terrain_curves(vec![ridge("c1", &points)]).unwrap();
    doc
}

#[test]
fn take_curves_reads_good_curves_and_leaves_bad_ones_as_extras() {
    // A good list moves out of the extras.
    let mut extras = Map::new();
    let good = ridge("c1", &[at(1.0, 2.0, 3.0)]);
    extras.insert(TERRAIN_CURVES_FIELD.to_owned(), json!([good]));
    assert_eq!(take_curves(&mut extras), vec![good]);
    assert!(!extras.contains_key(TERRAIN_CURVES_FIELD));
    // No field: nothing.
    assert!(take_curves(&mut Map::new()).is_empty());
    // Unreadable, or failing the checks: kept as read.
    for bad in [json!("ridges"), json!([ridge("c1", &[])])] {
        let mut extras = Map::new();
        extras.insert(TERRAIN_CURVES_FIELD.to_owned(), bad.clone());
        assert!(take_curves(&mut extras).is_empty());
        assert_eq!(extras[TERRAIN_CURVES_FIELD], bad);
    }
}

#[test]
fn curves_survive_saving_and_reopening() {
    // A curve round trips through a file; with none the field is left out.
    let doc = with_ridge();
    let text = doc.to_file_text("Ridges", "2026-12-16T00:00:00Z");
    let back = open_file(&text).unwrap();
    assert_eq!(back.terrain_curves(), doc.terrain_curves());
    let mut save = Map::new();
    document().write_terrain_curves(&mut save);
    assert!(!save.contains_key(TERRAIN_CURVES_FIELD));
}

#[test]
fn add_starts_a_curve_with_a_fresh_id_or_refuses() {
    // Ids count up past the largest in use.
    let mut doc = with_ridge();
    let id = doc.add_terrain_curve(at(9.0, 9.0, 1.0), 0.0, 20.0).unwrap();
    assert_eq!(id, "c2");
    assert_eq!(doc.terrain_curves()[1].points, vec![at(9.0, 9.0, 1.0)]);
    // A bad falloff changes nothing.
    assert!(doc.add_terrain_curve(at(0.0, 0.0, 1.0), 0.0, 1.0).is_err());
    assert_eq!(doc.terrain_curves().len(), 2);
    // The count limit applies.
    let mut full = document();
    let many = (0..MAX_TERRAIN_CURVES)
        .map(|i| ridge(&format!("c{}", i + 1), &[at(0.0, 0.0, 1.0)]))
        .collect();
    full.set_terrain_curves(many).unwrap();
    let err = full.add_terrain_curve(at(0.0, 0.0, 1.0), 0.0, 40.0);
    assert!(err.unwrap_err().to_string().contains("64"));
    assert!(full.set_terrain_curves(vec![ridge("", &[])]).is_err());
}

#[test]
fn points_insert_anywhere_but_past_the_end() {
    // At the end, then between, then refused past the end or too close.
    let mut doc = with_ridge();
    doc.insert_curve_point("c1", 2, at(100.0, 0.0, 1.0))
        .unwrap();
    doc.insert_curve_point("c1", 1, at(25.0, 5.0, 9.0)).unwrap();
    let xs: Vec<f64> = doc.terrain_curves()[0].points.iter().map(|p| p.x).collect();
    assert_eq!(xs, vec![0.0, 25.0, 50.0, 100.0]);
    let before = doc.clone();
    let err = doc
        .insert_curve_point("c1", 9, at(200.0, 0.0, 1.0))
        .unwrap_err();
    assert!(err.to_string().contains("no point 9"));
    assert!(doc.insert_curve_point("c1", 1, at(0.2, 0.0, 1.0)).is_err());
    assert!(doc.insert_curve_point("c7", 0, at(9.0, 0.0, 1.0)).is_err());
    assert_eq!(doc, before);
}

#[test]
fn move_and_raise_change_one_point_or_nothing() {
    let mut doc = with_ridge();
    doc.move_curve_point("c1", 1, 60.0, -10.0).unwrap();
    doc.set_curve_point_height("c1", 1, -3.0).unwrap();
    assert_eq!(doc.terrain_curves()[0].points[1], at(60.0, -10.0, -3.0));
    assert_eq!(doc.terrain_curves()[0].points[0], at(0.0, 0.0, 2.0));
    // Bad values, unknown points and unknown curves are refused without change.
    let before = doc.clone();
    assert!(doc.move_curve_point("c1", 1, f64::NAN, 0.0).is_err());
    assert!(doc.move_curve_point("c1", 1, 0.5, 0.0).is_err());
    assert!(doc.set_curve_point_height("c1", 0, 1e6).is_err());
    assert!(doc.set_curve_point_height("c1", 5, 1.0).is_err());
    let err = doc.set_curve_point_height("c9", 0, 1.0).unwrap_err();
    assert!(err.to_string().contains("c9"));
    assert_eq!(doc, before);
}

#[test]
fn removing_points_keeps_one_and_checks_the_gap() {
    // A middle point goes; the last one stays; a gap too small is refused.
    let mut doc = with_ridge();
    doc.insert_curve_point("c1", 1, at(25.0, 0.0, 4.0)).unwrap();
    doc.remove_curve_point("c1", 1).unwrap();
    assert_eq!(doc.terrain_curves()[0].points.len(), 2);
    assert!(doc.remove_curve_point("c1", 2).is_err());
    doc.remove_curve_point("c1", 0).unwrap();
    assert!(doc.remove_curve_point("c1", 0).is_err());
    let mut close = document();
    let bent = [at(0.0, 0.0, 1.0), at(5.0, 5.0, 1.0), at(0.5, 0.0, 1.0)];
    close.set_terrain_curves(vec![ridge("c1", &bent)]).unwrap();
    let err = close.remove_curve_point("c1", 1).unwrap_err();
    assert!(err.to_string().contains("apart"), "{err}");
}

#[test]
fn shape_and_removal_change_one_curve() {
    // New widths, refused widths, then removing the curve and an unknown one.
    let mut doc = with_ridge();
    doc.set_curve_shape("c1", 12.0, 80.0).unwrap();
    let c = &doc.terrain_curves()[0];
    assert_eq!((c.top_width_m, c.falloff_m), (12.0, 80.0));
    assert!(doc.set_curve_shape("c1", -1.0, 80.0).is_err());
    assert!(doc.set_curve_shape("c1", 4.0, 0.0).is_err());
    doc.remove_terrain_curve("c1").unwrap();
    assert!(doc.terrain_curves().is_empty());
    assert!(doc.remove_terrain_curve("c1").is_err());
}

#[test]
fn reversing_or_removing_elements_leaves_curves_alone() {
    // Curves are world positions, not track-relative.
    let mut ed = Editor::default();
    ed.open(with_ridge(), 0).unwrap();
    ed.reverse_direction(0).unwrap();
    ed.remove(2, 10_000).unwrap();
    assert_eq!(
        ed.document().terrain_curves(),
        with_ridge().terrain_curves()
    );
}
