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

#[test]
fn each_edit_is_an_undo_step_and_the_layout_holds_still() {
    // Add, move, raise, resize and remove, then undo all the way back.
    let mut ed = editor();
    let samples = ed.layout().samples.clone();
    let id = ed
        .add_terrain_point((10.0, 20.0), 4.0, 40.0, 1_000)
        .unwrap();
    ed.move_terrain_point(&id, (15.0, 25.0), 3_000).unwrap();
    ed.set_terrain_height(&id, 6.0, 5_000).unwrap();
    ed.set_terrain_radius(&id, 60.0, 7_000).unwrap();
    let p = ed.document().terrain_points()[0].clone();
    assert_eq!((p.x, p.z, p.height_m, p.radius_m), (15.0, 25.0, 6.0, 60.0));
    ed.remove_terrain_point(&id, 9_000).unwrap();
    assert!(ed.document().terrain_points().is_empty());
    assert_eq!(ed.layout().samples, samples);
    for _ in 0..5 {
        assert!(ed.undo());
    }
    assert!(ed.document().terrain_points().is_empty());
    // Only opening the stadium is left.
    assert!(ed.undo() && !ed.can_undo());
}

#[test]
fn one_drag_of_one_point_is_one_undo_step() {
    // Rapid moves of the same point merge; so do rapid height and radius changes.
    let mut ed = editor();
    let id = ed.add_terrain_point((0.0, 0.0), 1.0, 40.0, 1_000).unwrap();
    for (i, t) in (0..5).zip((3_000..).step_by(100)) {
        ed.move_terrain_point(&id, (f64::from(i), 0.0), t).unwrap();
    }
    for (i, t) in (0..5).zip((6_000..).step_by(100)) {
        ed.set_terrain_height(&id, f64::from(i), t).unwrap();
    }
    for (i, t) in (0..5).zip((9_000..).step_by(100)) {
        ed.set_terrain_radius(&id, 40.0 + f64::from(i), t).unwrap();
    }
    // Radius, height, move, add: four steps.
    for _ in 0..4 {
        assert!(ed.undo());
    }
    // Only opening the stadium is left.
    assert!(ed.undo() && !ed.can_undo());
}

#[test]
fn refused_edits_change_nothing_and_add_no_step() {
    let mut ed = editor();
    assert!(ed.add_terrain_point((0.0, 0.0), 1.0, 1.0, 1_000).is_err());
    assert!(ed.move_terrain_point("t1", (0.0, 0.0), 2_000).is_err());
    assert!(ed.set_terrain_height("t1", 1.0, 3_000).is_err());
    assert!(ed.set_terrain_radius("t1", 40.0, 4_000).is_err());
    assert!(ed.remove_terrain_point("t1", 5_000).is_err());
    // Only opening the stadium is left.
    assert!(ed.undo() && !ed.can_undo());
}
