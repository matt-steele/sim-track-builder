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

/// A 20 m line east.
fn line() -> Vec<MapPoint> {
    vec![MapPoint::new(0.0, 0.0), MapPoint::new(20.0, 0.0)]
}

#[test]
fn each_edit_is_an_undo_step_and_the_layout_holds_still() {
    let mut ed = editor();
    let samples = ed.layout().samples.clone();
    let id = ed.add_free_wall(WallKind::TyreWall, line(), 1_000).unwrap();
    ed.insert_free_point(&id, 1, MapPoint::new(10.0, 5.0), 2_000)
        .unwrap();
    ed.move_free_point(&id, 1, MapPoint::new(10.0, 9.0), 3_000)
        .unwrap();
    ed.remove_free_point(&id, 1, 4_000).unwrap();
    ed.set_free_wall_kind(&id, WallKind::Concrete, 5_000)
        .unwrap();
    ed.set_free_wall_height(&id, 2.0, 6_000).unwrap();
    assert_eq!(ed.free_walls()[0].height_m, 2.0);
    ed.remove_free_wall(&id, 7_000).unwrap();
    assert!(ed.free_walls().is_empty());
    assert_eq!(ed.layout().samples, samples);
    for _ in 0..7 {
        assert!(ed.undo());
    }
    assert!(ed.free_walls().is_empty());
    assert!(ed.redo());
    assert_eq!(ed.free_walls().len(), 1);
}

#[test]
fn a_drag_of_one_point_or_height_is_one_undo_step() {
    let mut ed = editor();
    let id = ed.add_free_wall(WallKind::Armco, line(), 1_000).unwrap();
    for (i, x) in [22.0, 24.0, 26.0].into_iter().enumerate() {
        let at = 10_000 + 20 * i as u64;
        ed.move_free_point(&id, 1, MapPoint::new(x, 0.0), at)
            .unwrap();
    }
    for (i, h) in [1.1, 1.2, 1.3].into_iter().enumerate() {
        ed.set_free_wall_height(&id, h, 11_000 + 20 * i as u64)
            .unwrap();
    }
    // The drags are two steps on top of the add: undo twice, then the add itself.
    assert!(ed.undo() && ed.undo());
    assert_eq!(ed.free_walls()[0].points[1], MapPoint::new(20.0, 0.0));
    assert!(ed.undo());
    assert!(ed.free_walls().is_empty());
}
