//! Unit tests for the start/finish in the session.

use super::*;
use crate::session::describe::START_MARK;
use crate::session::tests::stadium;
use serde_json::json;

#[test]
fn a_closed_circuit_shows_the_automatic_start() {
    let s = stadium();
    assert_eq!(s.start_element(), None);
    let view = s.start_view().expect("closed circuit");
    assert!(!view.chosen);
    assert_eq!(view.grid_slots, view.full_slots);
    assert_eq!(view.slots.len(), view.grid_slots);
    assert_eq!(view.boxes.len(), view.pit_boxes);
    // The line spans the road: its ends are a road width apart.
    let [a, b] = view.line;
    let width = (a[0] - b[0]).hypot(a[1] - b[1]);
    assert!((width - 8.0).abs() < 0.5, "{width}");
    // Forward is a unit vector.
    assert!((view.forward[0].hypot(view.forward[1]) - 1.0).abs() < 1e-4);
}

#[test]
fn choosing_and_dragging_the_start_line() {
    let mut s = stadium();
    assert!(s.set_start_element(Some(1)).is_err(), "a corner");
    s.set_start_element(Some(2)).expect("straight");
    assert_eq!(s.start_element(), Some(2));
    assert!(s.summary(2).ends_with(START_MARK));
    assert!(!s.summary(0).ends_with(START_MARK));
    // Drag the line to the pole slot's position: it moves back along the straight.
    let before = s.start_view().expect("chosen");
    assert!(before.chosen);
    let pole = before.slots[0].at;
    s.drag_start_line([f64::from(pole[0]), f64::from(pole[1])])
        .expect("drag");
    let after = s.start_view().expect("chosen");
    let moved = (after.line[0][0] - before.line[0][0]).hypot(after.line[0][1] - before.line[0][1]);
    assert!(moved > 4.0, "{moved}");
    s.set_start_element(None).expect("auto");
    assert_eq!(s.start_element(), None);
}

#[test]
fn nothing_to_draw_without_a_circuit_or_choice() {
    let mut s = Session::default();
    assert_eq!(s.start_view(), None);
    s.set_field(0, "lengthM", json!(200.0)).expect("long");
    s.set_start_element(Some(0)).expect("straight");
    assert!(
        s.start_view().is_some(),
        "a chosen straight shows on an open layout"
    );
}

#[test]
fn a_pit_lane_counts_its_own_boxes() {
    let mut s = stadium();
    s.add_pit_lane(0).unwrap();
    s.set_pit_setting("/boxes/count", json!(3.0)).unwrap();
    assert_eq!(s.start_view().unwrap().pit_boxes, 3);
    // The lane's boxes are drawn on the lane, not beside the straight.
    assert!(s.start_view().unwrap().boxes.is_empty());
    assert!(s.grid_pits_on_lane());
    // A lane that does not build leaves the boxes beside the straight.
    assert_eq!(s.pit_box_count(), Some(3));
    s.remove_pit_lane().unwrap();
    assert_eq!(s.pit_box_count(), None);
}

#[test]
fn the_start_line_drags_along_a_whole_run_of_straights() {
    let mut s = stadium();
    // Make the corner a straight so elements 0 to 2 are one run.
    s.change_kind(1, "straight").expect("straight");
    s.set_start_element(Some(0)).expect("straight");
    assert!(s.in_start_run(1) && s.in_start_run(2) && !s.in_start_run(3));
    for index in 0..3 {
        assert!(s.summary(index).ends_with(START_MARK), "element {index}");
    }
    // Dragging to a point on the run's last element moves the line past the first element.
    let layout = s.editor().layout();
    let target = layout.samples.iter().find(|p| p.element == 2).unwrap().pose;
    let first_length = layout.element_length_m(0);
    s.drag_start_line([target.x, -target.y]).expect("drag");
    let line = s.editor().document().start_line_m().expect("dragged");
    assert!(line > first_length, "{line} should be past {first_length}");
}

#[test]
fn dragging_the_automatic_start_line_chooses_the_nearest_straight() {
    let mut s = stadium();
    assert_eq!(s.start_element(), None);
    // A point on the first straight chooses it and puts the line there, in one undo step.
    let layout = s.editor().layout();
    let target = layout.samples.iter().find(|p| p.element == 2).unwrap().pose;
    s.drag_start_line([target.x, -target.y]).expect("drag");
    assert_eq!(s.start_element(), Some(2));
    assert!(s.start_view().expect("chosen").chosen);
    assert!(s.undo());
    assert_eq!(s.start_element(), None);
    // A point on a corner cannot hold the line, and nothing changes.
    let layout = s.editor().layout();
    let bend: Vec<_> = layout.samples.iter().filter(|p| p.element == 1).collect();
    let bend = bend[bend.len() / 2].pose;
    let r = s.drag_start_line([bend.x, -bend.y]);
    assert!(r.is_err());
    assert_eq!(s.start_element(), None);
}

#[test]
fn a_point_to_point_track_shows_its_separate_finish_line() {
    let mut s = Session::default();
    s.set_field(0, "lengthM", json!(300.0)).expect("long");
    assert!(s.start_view().is_none_or(|v| v.finish.is_none()));
    s.set_point_to_point(true).expect("point-to-point");
    let view = s
        .start_view()
        .expect("automatic start on the first straight");
    let finish = view.finish.expect("a separate finish line");
    // The finish spans the road and lies down the road from the start line.
    let [a, b] = finish.ends;
    assert!(((a[0] - b[0]).hypot(a[1] - b[1]) - 8.0).abs() < 0.5);
    let gap = (a[0] - view.line[0][0]).hypot(a[1] - view.line[0][1]);
    assert!(gap > 50.0, "{gap}");
    assert!((finish.forward[0].hypot(finish.forward[1]) - 1.0).abs() < 1e-4);
    // Back to a lap layout: no finish line of its own.
    s.set_point_to_point(false).expect("lap layout");
    assert!(s.start_view().is_none_or(|v| v.finish.is_none()));
}
