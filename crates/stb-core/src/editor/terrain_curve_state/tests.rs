//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::pit::test_support::{ids, stadium_spec};

/// An editor holding the stadium, opened at time 0.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

/// A curve point at world (`x`, `z`) raised `height_m`.
fn at(x: f64, z: f64, height_m: f64) -> CurvePoint {
    CurvePoint { x, z, height_m }
}

#[test]
fn each_edit_is_an_undo_step_and_the_layout_holds_still() {
    // Start, extend, move, raise, reshape, remove a point, remove the curve; undo back.
    let mut ed = editor();
    let samples = ed.layout().samples.clone();
    let id = ed
        .add_terrain_curve(at(0.0, 0.0, 4.0), (4.0, 40.0), 1_000)
        .unwrap();
    ed.insert_curve_point(&id, 1, at(50.0, 0.0, 6.0), 3_000)
        .unwrap();
    ed.insert_curve_point(&id, 2, at(90.0, 0.0, 2.0), 5_000)
        .unwrap();
    ed.move_curve_point(&id, 1, (55.0, 5.0), 7_000).unwrap();
    ed.set_curve_point_height(&id, 1, 8.0, 9_000).unwrap();
    ed.set_curve_shape(&id, (10.0, 60.0), 11_000).unwrap();
    let c = ed.document().terrain_curves()[0].clone();
    assert_eq!(c.points[1], at(55.0, 5.0, 8.0));
    assert_eq!((c.top_width_m, c.falloff_m), (10.0, 60.0));
    ed.remove_curve_point(&id, 2, 13_000).unwrap();
    ed.remove_terrain_curve(&id, 15_000).unwrap();
    assert!(ed.document().terrain_curves().is_empty());
    assert_eq!(ed.layout().samples, samples);
    for _ in 0..8 {
        assert!(ed.undo());
    }
    assert!(ed.document().terrain_curves().is_empty());
    // Only opening the stadium is left.
    assert!(ed.undo() && !ed.can_undo());
}

#[test]
fn one_drag_is_one_undo_step() {
    // Rapid moves of one point merge, as do its height and the curve's widths.
    let mut ed = editor();
    let id = ed
        .add_terrain_curve(at(0.0, 0.0, 1.0), (4.0, 40.0), 1_000)
        .unwrap();
    for (i, t) in (0..5).zip((3_000..).step_by(100)) {
        ed.move_curve_point(&id, 0, (f64::from(i), 0.0), t).unwrap();
    }
    for (i, t) in (0..5).zip((6_000..).step_by(100)) {
        ed.set_curve_point_height(&id, 0, f64::from(i), t).unwrap();
    }
    for (i, t) in (0..5).zip((9_000..).step_by(100)) {
        ed.set_curve_shape(&id, (f64::from(i), 40.0), t).unwrap();
    }
    // Three drags, then the add.
    for _ in 0..3 {
        assert!(ed.undo());
    }
    assert_eq!(
        ed.document().terrain_curves()[0].points[0],
        at(0.0, 0.0, 1.0)
    );
    assert!(ed.undo());
    assert!(ed.document().terrain_curves().is_empty());
}

#[test]
fn a_refused_edit_leaves_no_undo_step() {
    // A bad height changes nothing and records nothing.
    let mut ed = editor();
    let id = ed
        .add_terrain_curve(at(0.0, 0.0, 1.0), (4.0, 40.0), 1_000)
        .unwrap();
    assert!(ed.set_curve_point_height(&id, 0, 1e9, 2_000).is_err());
    assert!(ed.undo());
    assert!(ed.document().terrain_curves().is_empty());
}
