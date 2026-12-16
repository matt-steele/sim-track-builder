//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{ElevationPoint, FileMeta, open_file};
use crate::pit::test_support::{STRAIGHT_M, ids, stadium_spec};

/// An editor holding the stadium.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

/// A shape of `hold` and `falloff`.
fn shape(hold_m: f64, falloff_m: f64) -> SeamShape {
    SeamShape { hold_m, falloff_m }
}

#[test]
fn take_land_shape_reads_a_good_shape_and_leaves_a_bad_one_as_an_extra() {
    let mut extras = Map::new();
    extras.insert(LAND_SHAPE_FIELD.to_owned(), json!(shape(10.0, 5.0)));
    assert_eq!(take_land_shape(&mut extras), Some(shape(10.0, 5.0)));
    assert!(!extras.contains_key(LAND_SHAPE_FIELD));
    assert_eq!(take_land_shape(&mut Map::new()), None);
    for bad in [
        json!("soft"),
        json!({"holdM": -1.0, "falloffM": 5.0}),
        json!({"holdM": 1.0}),
    ] {
        let mut extras = Map::new();
        extras.insert(LAND_SHAPE_FIELD.to_owned(), bad);
        assert_eq!(take_land_shape(&mut extras), None);
        assert!(extras.contains_key(LAND_SHAPE_FIELD));
    }
}

#[test]
fn the_default_is_off_until_set_and_is_one_undo_step() {
    let mut editor = editor();
    assert_eq!(editor.document().land_shape(), None);
    assert!(editor.land_shapes().is_none());
    editor.set_land_shape(Some(shape(7.5, 7.5)), 1).unwrap();
    editor.set_land_shape(Some(shape(9.0, 7.5)), 2).unwrap();
    assert_eq!(editor.document().land_shape(), Some(shape(9.0, 7.5)));
    // The two quick changes are one step.
    assert!(editor.undo());
    assert_eq!(editor.document().land_shape(), None);
    assert!(editor.set_land_shape(Some(shape(-1.0, 1.0)), 3).is_err());
}

#[test]
fn a_markers_override_changes_the_shape_near_it_only() {
    let mut editor = editor();
    editor.set_land_shape(Some(shape(7.5, 7.5)), 1).unwrap();
    let id = editor
        .add_elevation_point(crate::layout::Station::new("e1", 0.5), 3.0, 2)
        .unwrap();
    // With no override the shape is the default everywhere.
    let near = |editor: &Editor| editor.land_shapes().unwrap().at_s(STRAIGHT_M / 2.0);
    assert_eq!(near(&editor), shape(7.5, 7.5));
    editor
        .set_elevation_shape(&id, Some(30.0), None, 3)
        .unwrap();
    assert_eq!(near(&editor), shape(30.0, 7.5));
    // Away from the marker (a circuit with one marker is its shape everywhere).
    assert_eq!(editor.land_shapes().unwrap().at_s(0.0), shape(30.0, 7.5));
    editor.set_elevation_shape(&id, None, None, 4).unwrap();
    assert_eq!(near(&editor), shape(7.5, 7.5));
}

#[test]
fn overrides_blend_smoothly_between_markers() {
    let mut editor = editor();
    editor.set_land_shape(Some(shape(0.0, 0.0)), 1).unwrap();
    let a = editor
        .add_elevation_point(crate::layout::Station::new("e1", 0.25), 0.0, 2)
        .unwrap();
    let b = editor
        .add_elevation_point(crate::layout::Station::new("e1", 0.75), 0.0, 3)
        .unwrap();
    editor
        .set_elevation_shape(&b, Some(20.0), Some(20.0), 4)
        .unwrap();
    let shapes = editor.land_shapes().unwrap();
    assert_eq!(shapes.at_s(STRAIGHT_M * 0.25), shape(0.0, 0.0));
    assert_eq!(shapes.at_s(STRAIGHT_M * 0.75), shape(20.0, 20.0));
    assert_eq!(shapes.at_s(STRAIGHT_M * 0.5), shape(10.0, 10.0));
    let _ = a;
}

#[test]
fn at_plan_finds_the_nearest_road() {
    let mut editor = editor();
    editor.set_land_shape(Some(shape(0.0, 0.0)), 1).unwrap();
    let id = editor
        .add_elevation_point(crate::layout::Station::new("e1", 0.5), 0.0, 2)
        .unwrap();
    editor
        .set_elevation_shape(&id, Some(12.0), Some(3.0), 3)
        .unwrap();
    let pose = editor.layout().track_at(100.0).pose;
    let at = editor
        .land_shapes()
        .unwrap()
        .at_plan((pose.x + 0.2, pose.y + 0.2));
    assert_eq!(at, shape(12.0, 3.0));
}

#[test]
fn bad_overrides_and_unknown_ids_are_refused() {
    let mut editor = editor();
    let id = editor
        .add_elevation_point(crate::layout::Station::new("e1", 0.5), 0.0, 1)
        .unwrap();
    assert!(
        editor
            .set_elevation_shape(&id, Some(-1.0), None, 2)
            .is_err()
    );
    assert!(
        editor
            .set_elevation_shape(&id, None, Some(1000.0), 2)
            .is_err()
    );
    assert!(editor.set_elevation_shape("h99", None, None, 2).is_err());
    assert_eq!(editor.document().elevation_points()[0].hold_m, None);
}

#[test]
fn the_shape_and_overrides_survive_saving_and_reopening() {
    let mut editor = editor();
    editor.set_land_shape(Some(shape(7.5, 12.0)), 1).unwrap();
    let id = editor
        .add_elevation_point(crate::layout::Station::new("e1", 0.5), 3.0, 2)
        .unwrap();
    editor
        .set_elevation_shape(&id, Some(20.0), None, 3)
        .unwrap();
    let text = editor.document().to_file_text("t", "2026-12-16T00:00:00Z");
    let again = open_file(&text).unwrap();
    assert_eq!(again.land_shape(), Some(shape(7.5, 12.0)));
    assert_eq!(again.elevation_points()[0].hold_m, Some(20.0));
    assert_eq!(again.elevation_points()[0].falloff_m, None);
    // A track with neither writes neither field.
    let plain = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    let mut save = Map::new();
    plain.write_land_shape(&mut save);
    assert!(save.is_empty());
}

#[test]
fn shaping_a_fitted_marker_makes_it_the_users_so_a_refit_keeps_it() {
    // An automatically placed marker, as a terrain fit leaves it.
    let mut doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    doc.elevation.push(ElevationPoint {
        id: "e9".to_owned(),
        at: crate::layout::Station::new("e1", 0.5),
        left_m: 1.0,
        right_m: 1.0,
        linked: true,
        auto: true,
        hold_m: None,
        falloff_m: None,
    });
    doc.set_elevation_shape("e9", Some(30.0), None).unwrap();
    // Its overrides are saved with it and a refit now pins it instead of replacing it.
    assert!(!doc.elevation[0].auto);
    assert_eq!(doc.elevation[0].hold_m, Some(30.0));
}
