//! Unit tests for the undo history.

use super::*;

#[test]
fn undo_and_redo_walk_the_stacks() {
    let mut h = History::default();
    assert!(!h.can_undo() && !h.can_redo());
    assert_eq!(h.undo(0), None);
    assert_eq!(h.redo(0), None);
    h.record(1, None, 0);
    h.record(2, None, 0);
    assert_eq!(h.undo(3), Some(2));
    assert!(h.can_redo());
    assert_eq!(h.undo(2), Some(1));
    assert_eq!(h.redo(1), Some(2));
    assert_eq!(h.redo(2), Some(3));
    assert!(!h.can_redo());
}

#[test]
fn a_new_change_clears_redo() {
    let mut h = History::default();
    h.record(1, None, 0);
    assert_eq!(h.undo(2), Some(1));
    h.record(1, None, 0);
    assert!(!h.can_redo());
}

#[test]
fn one_drag_is_one_step() {
    let mut h = History::default();
    h.record(1, Some("w"), 0);
    h.record(2, Some("w"), 500);
    h.record(3, Some("w"), 900);
    assert_eq!(h.undo(4), Some(1));
    assert!(!h.can_undo());
    // A pause, another key, or no key starts a new step.
    h.record(1, Some("w"), 0);
    h.record(2, Some("w"), MERGE_WINDOW_MS + 1);
    h.record(3, Some("x"), MERGE_WINDOW_MS + 2);
    h.record(4, None, MERGE_WINDOW_MS + 3);
    h.record(5, None, MERGE_WINDOW_MS + 4);
    assert_eq!(h.past, vec![1, 2, 3, 4, 5]);
}

#[test]
fn the_oldest_step_is_dropped_at_the_limit() {
    let mut h = History::default();
    for i in 0..=HISTORY_LIMIT {
        h.record(i, None, 0);
    }
    assert_eq!(h.past.len(), HISTORY_LIMIT);
    assert_eq!(h.past[0], 1);
}
