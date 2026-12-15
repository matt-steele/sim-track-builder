//! Unit tests for undo and redo.

use super::*;

#[test]
fn undo_and_redo_walk_the_steps() {
    let mut h = History::default();
    assert!(!h.can_undo() && !h.can_redo());
    h.record(1, None, 0);
    h.record(2, None, 10);
    assert!(h.can_undo());
    assert_eq!(h.undo(3), Some(2));
    assert!(h.can_redo());
    assert_eq!(h.redo(2), Some(3));
    assert_eq!(h.undo(3), Some(2));
    assert_eq!(h.undo(2), Some(1));
    assert_eq!(h.undo(1), None);
}

#[test]
fn a_new_change_clears_redo() {
    let mut h = History::default();
    h.record(1, None, 0);
    assert_eq!(h.undo(2), Some(1));
    h.record(1, None, 5);
    assert!(!h.can_redo());
    assert_eq!(h.redo(9), None);
}

#[test]
fn one_gesture_merges_into_one_step() {
    let mut h = History::default();
    h.record(1, Some("drag"), 0);
    h.record(2, Some("drag"), 500);
    h.record(3, Some("drag"), 900);
    assert_eq!(h.undo(4), Some(1));
    assert!(!h.can_undo());
}

#[test]
fn a_pause_or_another_key_starts_a_new_step() {
    let mut h = History::default();
    h.record(1, Some("drag"), 0);
    h.record(2, Some("drag"), MERGE_WINDOW_MS);
    h.record(3, Some("other"), MERGE_WINDOW_MS + 1);
    h.record(4, None, MERGE_WINDOW_MS + 2);
    h.record(5, None, MERGE_WINDOW_MS + 3);
    assert_eq!(h.undo(6), Some(5));
    assert_eq!(h.undo(5), Some(4));
    assert_eq!(h.undo(4), Some(3));
    assert_eq!(h.undo(3), Some(2));
}

#[test]
fn undo_breaks_a_merge() {
    let mut h = History::default();
    h.record(1, Some("drag"), 0);
    assert_eq!(h.undo(2), Some(1));
    h.record(1, Some("drag"), 10);
    assert!(h.can_undo());
}

#[test]
fn the_oldest_steps_drop_off_past_the_limit() {
    let mut h = History::default();
    for i in 0..HISTORY_LIMIT + 5 {
        h.record(i, None, i as u64);
    }
    let mut count = 0;
    let mut last = None;
    while let Some(s) = h.undo(0) {
        count += 1;
        last = Some(s);
    }
    assert_eq!(count, HISTORY_LIMIT);
    assert_eq!(last, Some(5));
}

#[test]
fn continues_only_for_the_same_key_inside_the_window() {
    let mut h: History<i32> = History::default();
    assert!(!h.continues(Some("drag"), 0));
    h.record(1, Some("drag"), 0);
    assert!(h.continues(Some("drag"), MERGE_WINDOW_MS - 1));
    assert!(!h.continues(Some("drag"), MERGE_WINDOW_MS));
    assert!(!h.continues(Some("other"), 1));
    assert!(!h.continues(None, 1));
}
