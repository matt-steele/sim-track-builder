//! Unit tests for the start/finish the map draws.

use super::*;
use crate::editor::open_file;
use serde_json::json;

/// A closed stadium: two 300 m straights joined by left 180° corners.
const STADIUM: &str = r#"{"format": "stb-track", "version": 2, "track": {"closed": true, "elements": [
    {"kind": "straight", "widthM": 10, "lengthM": 300},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single"},
    {"kind": "straight", "widthM": 10, "lengthM": 300},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single"}]}}"#;

/// An editor holding the stadium.
fn stadium() -> Editor {
    let mut editor = Editor::default();
    editor.open(open_file(STADIUM).unwrap(), 0).unwrap();
    editor
}

#[test]
fn an_open_layout_with_no_chosen_straight_has_no_start() {
    assert_eq!(Editor::default().start_marks(), None);
}

#[test]
fn a_closed_circuit_shows_where_export_puts_the_start() {
    let marks = stadium().start_marks().expect("closed circuit");
    assert!(!marks.chosen);
    assert_eq!(marks.markers, WANTED_MARKERS);
    assert_eq!(marks.slots.len(), WANTED_MARKERS.grid_slots);
    assert!((marks.full_grid_m - 172.0).abs() < 1e-9);
    // Pole is just behind the line, on the left.
    let (pole_s, pole_lateral) = marks.slots[0];
    assert!(pole_s < marks.line_s && pole_lateral > 0.0);
}

#[test]
fn a_chosen_straight_shows_the_dragged_line() {
    let mut editor = stadium();
    editor.set_start_element(Some(2), 0).unwrap();
    editor.set_start_line(100.0, 10).unwrap();
    let marks = editor.start_marks().expect("chosen");
    assert!(marks.chosen);
    let straight_start = editor.layout().element_starts[2];
    assert!((marks.line_s - (straight_start + 100.0)).abs() < 1e-9);
    assert_eq!(marks.slots.len(), marks.markers.grid_slots);
}

#[test]
fn a_too_short_chosen_straight_shows_nothing() {
    let mut editor = stadium();
    editor.set_start_element(Some(2), 0).unwrap();
    editor.set_field(2, "lengthM", json!(30.0), 5_000).unwrap();
    assert_eq!(editor.start_marks(), None);
}

#[test]
fn slots_behind_the_lap_start_wrap_round() {
    let mut editor = stadium();
    editor.set_start_element(Some(0), 0).unwrap();
    editor.set_start_line(20.0, 10).unwrap();
    let marks = editor.start_marks().expect("chosen");
    let length = editor.layout().length_m;
    assert!(marks.slots.iter().all(|&(s, _)| (0.0..length).contains(&s)));
}
