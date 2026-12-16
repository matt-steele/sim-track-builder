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
    let wanted = stadium().document().wanted_markers();
    assert_eq!(marks.markers, wanted);
    assert_eq!(marks.slots.len(), wanted.grid_slots);
    // The boxes run ahead of the line, right of the road (10 m half width, 10 m gap).
    assert_eq!(marks.boxes.len(), wanted.pit_boxes);
    let (first_s, first_lateral) = marks.boxes[0];
    assert!((first_s - (marks.line_s + 20.0)).abs() < 1e-6);
    assert!((first_lateral + 15.0).abs() < 1e-6);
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

#[test]
fn the_marks_follow_the_grid_design() {
    // Pole on the right, single file, six slots and boxes on the left.
    let mut editor = stadium();
    for (name, value) in [
        ("poleSide", json!("right")),
        ("columns", json!(1)),
        ("slots", json!(6.0)),
        ("pitSide", json!("left")),
    ] {
        editor.set_grid_setting(name, value, 0).unwrap();
    }
    let marks = editor.start_marks().expect("closed circuit");
    assert_eq!(marks.slots.len(), 6);
    assert!(marks.slots.iter().all(|&(_, lateral)| lateral == 0.0));
    assert!(marks.boxes.iter().all(|&(_, lateral)| lateral > 0.0));
}

#[test]
fn a_point_to_point_track_shows_its_start_near_the_bottom_and_its_finish() {
    // The stadium opened as point-to-point (T-071): it starts on its first straight.
    let mut editor = stadium();
    assert_eq!(stadium().start_marks().unwrap().finish_s, None);
    assert_eq!(editor.finish_s(), None);
    editor.set_point_to_point(true, 1_000).unwrap();
    let marks = editor.start_marks().expect("start on the first straight");
    let length = editor.layout().length_m;
    assert!(marks.line_s < 300.0);
    let runout = editor.finish_runout_m(&AiParams::default()).unwrap();
    assert_eq!(marks.finish_s, Some(length - runout));
    assert_eq!(editor.finish_s(), marks.finish_s);
}

#[test]
fn a_point_to_point_road_starting_with_a_bend_shows_the_start_export_uses() {
    // The stadium opened at a corner: no straight at the bottom, so the whole grid sits
    // behind a line near the start, where export puts the start gate.
    let mut editor = stadium();
    editor.set_point_to_point(true, 1_000).unwrap();
    assert!(editor.reverse_direction(2_000).is_ok());
    assert!(
        editor.auto_start_fit().is_none(),
        "the road starts with a bend"
    );
    let marks = editor.start_marks().expect("a start on a bend too");
    let wanted = editor.start_wanted();
    let (behind, _) = marker_extent(wanted, &editor.document().grid().shape);
    assert_eq!(marks.markers, wanted);
    assert!((marks.line_s - (behind + START_MARGIN_M)).abs() < 1e-9);
}
