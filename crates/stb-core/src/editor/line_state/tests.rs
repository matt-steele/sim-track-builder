//! Unit tests for the editor's racing line actions.

use super::*;
use crate::editor::open_file;
use crate::line::OUTPUT_STEP_M;

/// An editor on the default layout: a straight, a 90° corner and a straight.
fn editor() -> Editor {
    Editor::default()
}

#[test]
fn the_default_layout_has_a_widest_arc_line() {
    let e = editor();
    let ids: Vec<_> = e
        .racing_line()
        .handles
        .iter()
        .map(|h| h.id.as_str())
        .collect();
    assert_eq!(ids, ["c0-entry", "c0-apex-0", "c0-exit"]);
    assert!(e.racing_line().points.len() as f64 > e.layout().length_m / OUTPUT_STEP_M * 0.9);
}

#[test]
fn dragging_a_point_moves_the_line_and_one_drag_is_one_undo_step() {
    let mut e = editor();
    let apex = e.racing_line().handles[1].clone();
    e.move_line_point(&apex.id, apex.track_s + 2.0, 0.5, 0)
        .unwrap();
    e.move_line_point(&apex.id, apex.track_s + 3.0, 0.4, 10)
        .unwrap();
    let moved = &e.racing_line().handles[1];
    assert!(moved.edited);
    assert!((moved.track_s - apex.track_s - 3.0).abs() < 1e-9 && moved.offset_m == 0.4);
    assert!(e.undo());
    assert_eq!(e.racing_line().handles[1], apex);
    assert!(!e.can_undo());
    assert!(e.move_line_point("nope", 0.0, 0.0, 20).is_err());
}

#[test]
fn adds_moves_and_removes_its_own_points() {
    let mut e = editor();
    let id = e
        .add_line_point(5.0, 1.0, Some(HandleKind::Apex), 0)
        .unwrap();
    assert_eq!(id, "u1");
    e.move_line_point(&id, 8.0, 1.5, 100_000).unwrap();
    let point = e.racing_line().handles.iter().find(|h| h.id == id).unwrap();
    assert_eq!(
        (point.track_s, point.offset_m, point.added),
        (8.0, 1.5, true)
    );
    e.remove_line_point(&id, 200_000).unwrap();
    assert!(e.racing_line().handles.iter().all(|h| h.id != id));
    assert!(e.add_line_point(f64::NAN, 0.0, None, 300_000).is_err());
}

#[test]
fn removing_a_default_point_hides_it_until_reset() {
    let mut e = editor();
    e.remove_line_point("c0-apex-0", 0).unwrap();
    assert_eq!(e.racing_line().handles.len(), 2);
    assert!(e.remove_line_point("c0-apex-0", 1).is_err());
    e.reset_line(100_000).unwrap();
    assert_eq!(e.racing_line().handles.len(), 3);
    assert!(!e.document().line_edits().is_edited());
    // Undo brings the removal back with its line.
    assert!(e.undo());
    assert_eq!(e.racing_line().handles.len(), 2);
}

#[test]
fn line_edits_survive_a_save_and_reopen() {
    let mut e = editor();
    e.move_line_point("c0-apex-0", 60.0, 1.0, 0).unwrap();
    e.add_line_point(10.0, -1.0, None, 100_000).unwrap();
    let text = e.document().to_file_text("Line", "2026-12-15T00:00:00Z");
    let mut reopened = editor();
    reopened.open(open_file(&text).unwrap(), 0).unwrap();
    assert_eq!(reopened.document().line_edits(), e.document().line_edits());
    assert_eq!(reopened.racing_line(), e.racing_line());
}
