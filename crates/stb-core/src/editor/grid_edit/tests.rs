//! Unit tests for the parent module.
use super::*;
use crate::editor::FileMeta;
use crate::pit::test_support::{ids, stadium_spec};

/// An editor holding the stadium (a closed circuit), opened at time 0.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

/// Where the editor's start view puts slot or box `index`, as (lap distance, lateral).
fn place_of(ed: &Editor, kind: MarkerKind, index: usize) -> (f64, f64) {
    let marks = ed.start_marks().unwrap();
    match kind {
        MarkerKind::Slot => marks.slots[index],
        MarkerKind::Box => marks.boxes[index],
    }
}

#[test]
fn moving_a_slot_puts_it_where_asked_and_leaves_the_others() {
    let mut ed = editor();
    let before = ed.start_marks().unwrap();
    let (s, lateral) = before.slots[2];
    ed.move_marker(MarkerKind::Slot, 2, (s + 3.0, lateral - 1.0), 10)
        .unwrap();
    let (moved_s, moved_lat) = place_of(&ed, MarkerKind::Slot, 2);
    assert!((moved_s - (s + 3.0)).abs() < 1e-6, "{moved_s} {s}");
    assert!((moved_lat - (lateral - 1.0)).abs() < 1e-6);
    let after = ed.start_marks().unwrap();
    assert_eq!(after.slots[3], before.slots[3]);
    assert_eq!(after.slots.len(), 12);
}

#[test]
fn moving_a_box_follows_the_road_edge_and_is_one_undo_step_per_drag() {
    let mut ed = editor();
    let (s, lateral) = place_of(&ed, MarkerKind::Box, 0);
    for (i, d) in [1.0, 2.0, 3.0].into_iter().enumerate() {
        ed.move_marker(MarkerKind::Box, 0, (s + d, lateral - d), 100 + i as u64)
            .unwrap();
    }
    let (moved_s, moved_lat) = place_of(&ed, MarkerKind::Box, 0);
    assert!((moved_s - (s + 3.0)).abs() < 1e-6);
    assert!((moved_lat - (lateral - 3.0)).abs() < 1e-6);
    assert!(ed.undo());
    assert_eq!(place_of(&ed, MarkerKind::Box, 0), (s, lateral));
}

#[test]
fn a_move_beyond_the_limits_stops_at_them() {
    let mut ed = editor();
    let (s, lateral) = place_of(&ed, MarkerKind::Slot, 0);
    ed.move_marker(MarkerKind::Slot, 0, (s + 500.0, lateral + 500.0), 0)
        .unwrap();
    let nudge = ed.document().grid().shape.slot_nudges[0];
    assert_eq!(nudge.along_m, MAX_NUDGE_ALONG_M);
    assert_eq!(nudge.lateral_m, MAX_NUDGE_LATERAL_M);
}

#[test]
fn adding_puts_a_new_last_marker_where_asked() {
    let mut ed = editor();
    let marks = ed.start_marks().unwrap();
    let (s, lateral) = marks.slots[11];
    ed.add_marker_at(MarkerKind::Slot, (s - 2.0, lateral + 2.0), 0)
        .unwrap();
    assert_eq!(ed.document().grid().slots, 13);
    // The line may shift to fit a longer grid, so measure from it: the new slot is
    // 2 m further behind the line than slot 11, and 2 m more left.
    let after = ed.start_marks().unwrap();
    let (new_s, new_lat) = after.slots[12];
    let behind_old = marks.line_s - s;
    let behind_new = after.line_s - new_s;
    let wrap = |d: f64| (d + 500.0).rem_euclid(1000.0) - 500.0;
    assert!((wrap(behind_new) - wrap(behind_old) - 2.0).abs() < 1e-6);
    assert!((new_lat - (lateral + 2.0)).abs() < 1e-6);
    assert!(ed.undo());
    assert_eq!(ed.document().grid().slots, 12);
}

#[test]
fn removing_renumbers_and_resetting_puts_one_back() {
    let mut ed = editor();
    let before = ed.start_marks().unwrap();
    ed.move_marker(
        MarkerKind::Box,
        3,
        (before.boxes[3].0 + 5.0, before.boxes[3].1),
        0,
    )
    .unwrap();
    ed.reset_marker(MarkerKind::Box, 3, 1000).unwrap();
    assert_eq!(ed.start_marks().unwrap().boxes, before.boxes);
    ed.remove_marker(MarkerKind::Slot, 0, 2000).unwrap();
    assert_eq!(ed.start_marks().unwrap().slots.len(), 11);
    assert!(ed.remove_marker(MarkerKind::Slot, 11, 3000).is_err());
}

#[test]
fn missing_markers_a_pit_lane_and_a_missing_start_are_refused() {
    let mut ed = editor();
    assert!(ed.move_marker(MarkerKind::Slot, 99, (0.0, 0.0), 0).is_err());
    assert!(ed.reset_marker(MarkerKind::Box, 99, 0).is_err());
    // An editor with nothing open has no start line.
    let mut empty = Editor::default();
    assert!(
        empty
            .move_marker(MarkerKind::Slot, 0, (0.0, 0.0), 0)
            .is_err()
    );
    assert!(
        empty
            .add_marker_at(MarkerKind::Slot, (0.0, 0.0), 0)
            .is_err()
    );
}

#[test]
fn open_layouts_do_not_wrap_the_distance() {
    let mut layout = editor().layout().clone();
    layout.length_m = 100.0;
    layout.closed = false;
    assert_eq!(wrapped(80.0, &layout), 80.0);
    layout.closed = true;
    assert_eq!(wrapped(80.0, &layout), -20.0);
    assert_eq!(wrapped(-80.0, &layout), 20.0);
}

#[test]
fn adding_past_the_most_is_refused_with_the_designs_reason() {
    let mut ed = editor();
    let (s, lateral) = place_of(&ed, MarkerKind::Slot, 0);
    ed.set_grid_setting("slots", serde_json::json!(24), 0)
        .unwrap();
    let error = ed
        .add_marker_at(MarkerKind::Slot, (s, lateral), 1)
        .unwrap_err();
    assert!(error.to_string().contains("count"), "{error}");
    assert_eq!(ed.document().grid().slots, 24);
}
