//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::pit::test_support::{STRAIGHT_M, ids, stadium_spec};

/// An editor holding the stadium, opened at time 0.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

/// Adds a concrete wall on the left from 50 m to 150 m; returns its id.
fn add(ed: &mut Editor, now_ms: u64) -> String {
    ed.add_wall((WallKind::Concrete, Side::Left), (50.0, 150.0), 3.0, now_ms)
        .unwrap()
}

#[test]
fn station_at_s_finds_the_element_and_refuses_nan() {
    let ed = editor();
    let at = ed.station_at_s(STRAIGHT_M / 2.0).unwrap();
    assert_eq!((at.element.as_str(), at.fraction), ("e1", 0.5));
    assert!(ed.station_at_s(f64::NAN).is_err());
    assert!(ed.station_at_s(f64::INFINITY).is_err());
}

#[test]
fn each_edit_is_an_undo_step_and_the_layout_holds_still() {
    let mut ed = editor();
    let samples = ed.layout().samples.clone();
    let id = add(&mut ed, 1_000);
    ed.set_wall_kind(&id, WallKind::TyreWall, 3_000).unwrap();
    ed.set_wall_side(&id, Side::Right, 5_000).unwrap();
    ed.set_wall_height(&id, 1.5, 7_000).unwrap();
    ed.set_wall_offset(&id, 4.0, 9_000).unwrap();
    ed.move_wall_end(&id, WallEnd::End, 200.0, 11_000).unwrap();
    let w = ed.document().walls()[0].clone();
    assert_eq!(
        (w.kind, w.side, w.height_m, w.offset_m),
        (WallKind::TyreWall, Side::Right, 1.5, 4.0)
    );
    assert_eq!(w.end.fraction, 0.5);
    ed.remove_wall(&id, 13_000).unwrap();
    assert!(ed.document().walls().is_empty());
    assert_eq!(ed.layout().samples, samples);
    for _ in 0..7 {
        assert!(ed.undo());
    }
    assert!(ed.document().walls().is_empty());
    // Only opening the stadium is left.
    assert!(ed.undo() && !ed.can_undo());
}

#[test]
fn one_drag_is_one_undo_step() {
    let mut ed = editor();
    let id = add(&mut ed, 1_000);
    // Rapid changes of one value merge into one step each.
    for (k, t) in [10_000_u64, 10_050, 10_100].into_iter().enumerate() {
        ed.set_wall_height(&id, 1.0 + k as f64 * 0.1, t).unwrap();
    }
    for (k, t) in [20_000_u64, 20_050].into_iter().enumerate() {
        ed.move_wall_end(&id, WallEnd::Start, 40.0 - k as f64, t)
            .unwrap();
    }
    for t in [30_000_u64, 30_050] {
        ed.set_wall_offset(&id, 5.0, t).unwrap();
    }
    // Three drags, then the add, then opening.
    for _ in 0..4 {
        assert!(ed.undo());
    }
    assert!(ed.document().walls().is_empty());
}

#[test]
fn refused_edits_leave_no_undo_step() {
    let mut ed = editor();
    let id = add(&mut ed, 1_000);
    assert!(ed.set_wall_height(&id, 99.0, 2_000).is_err());
    assert!(
        ed.move_wall_end(&id, WallEnd::End, f64::NAN, 3_000)
            .is_err()
    );
    assert!(
        ed.add_wall((WallKind::Armco, Side::Left), (f64::NAN, 1.0), 3.0, 4_000)
            .is_err()
    );
    assert!(ed.undo());
    assert!(ed.document().walls().is_empty());
}

#[test]
fn wall_spans_report_each_wall() {
    let mut ed = editor();
    add(&mut ed, 1_000);
    let spans = ed.wall_spans();
    assert_eq!(spans.len(), 1);
    let span = spans[0].1.as_ref().unwrap();
    assert!((span.from_s - 50.0).abs() < 1e-9 && (span.to_s - 150.0).abs() < 1e-9);
}
