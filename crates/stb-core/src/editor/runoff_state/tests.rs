//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::pit::test_support::{ids, stadium_spec};

/// A point on `element`, `fraction` along it, `offset_m` out.
fn point(element: &str, fraction: f64, offset_m: f64) -> BoundaryPoint {
    BoundaryPoint {
        at: Station::new(element, fraction),
        offset_m,
        height_offset_m: 0.0,
    }
}

/// An editor on the stadium holding gravel trap `a1` beside the first hairpin.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
        .add_runoff_area(
            SurfaceKind::Gravel,
            Side::Right,
            (Station::new("e2", 0.1), Station::new("e2", 0.9)),
            vec![point("e2", 0.3, 20.0), point("e2", 0.7, 20.0)],
            1,
        )
        .unwrap();
    editor
}

/// Area `a1`.
fn area(editor: &Editor) -> &crate::ground::RunoffArea {
    &editor.document().runoff_areas()[0]
}

#[test]
fn a_drag_is_one_undo_step() {
    let mut e = editor();
    for (k, f) in [0.3, 0.32, 0.34].into_iter().enumerate() {
        e.move_runoff_point("a1", 0, (Station::new("e2", f), 22.0), 10 + k as u64)
            .unwrap();
    }
    for (k, h) in [0.5, 1.0].into_iter().enumerate() {
        e.set_runoff_height("a1", 0, h, 20 + k as u64).unwrap();
    }
    for (k, f) in [0.09, 0.08].into_iter().enumerate() {
        e.set_runoff_anchor("a1", AreaEnd::Start, Station::new("e2", f), 30 + k as u64)
            .unwrap();
    }
    e.set_runoff_anchor("a1", AreaEnd::End, Station::new("e2", 0.92), 40)
        .unwrap();
    assert_eq!(area(&e).points[0].at.fraction, 0.34);
    // End anchor, start anchor drag, height drag, point drag: four steps back to the start.
    for _ in 0..4 {
        assert!(e.undo());
    }
    assert_eq!(area(&e).points[0].at.fraction, 0.3);
    assert_eq!(area(&e).start.fraction, 0.1);
}

#[test]
fn every_area_edit_is_undoable() {
    let mut e = editor();
    e.rename_runoff_area("a1", "T2", 100).unwrap();
    e.set_runoff_surface("a1", SurfaceKind::Sand, 200).unwrap();
    e.insert_runoff_point("a1", 1, point("e2", 0.5, 25.0), 300)
        .unwrap();
    e.remove_runoff_point("a1", 1, 400).unwrap();
    e.shift_runoff_layer("a1", true, 500).unwrap();
    e.remove_runoff_area("a1", 600).unwrap();
    assert!(e.document().runoff_areas().is_empty());
    // Shifting the only area changes nothing, so it adds no step.
    for _ in 0..4 {
        assert!(e.undo());
    }
    assert_eq!(area(&e).name, "T2");
    assert!(e.undo());
    assert_eq!(area(&e).name, "Gravel trap 1");
    assert!(e.undo());
    assert!(e.document().runoff_areas().is_empty());
    assert_eq!(end_name(AreaEnd::End), "end");
}
