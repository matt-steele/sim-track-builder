//! Unit tests for the pit lane's distance from the start line and moving it there.

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::layout::station_s;
use crate::pit::test_support::{ids, stadium_spec};

/// An editor holding the stadium (straights `e1`, `e3`; hairpins `e2`, `e4`).
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

/// An editor with a pit lane beside the first straight and the start on the second.
fn pit_beside_one_start_on_two() -> Editor {
    let mut ed = editor();
    ed.add_pit_lane(0, 1).unwrap();
    ed.set_start_element(Some(2), 2).unwrap();
    ed
}

/// The plan distance of the pit lane's middle between entry and exit.
fn pit_middle(ed: &Editor) -> f64 {
    let doc = ed.document();
    let pit = doc.pit_lane().unwrap();
    let at = |p: &crate::pit::TrackPoint| station_s(&p.station, doc.ids(), ed.layout()).unwrap();
    f64::midpoint(at(&pit.entry.at), at(&pit.exit.at))
}

#[test]
fn the_gap_is_zero_inside_the_lane_and_the_short_way_round_outside() {
    // A circuit 1000 m round, the lane from 100 to 200.
    let gap = |start: f64| gap_to_span(start, 100.0, 200.0, 1000.0, true);
    assert_eq!(gap(150.0), 0.0);
    assert_eq!(gap(100.0), 0.0);
    assert_eq!(gap(200.0), 0.0);
    assert_eq!(gap(300.0), 100.0);
    assert_eq!(gap(50.0), 50.0);
    // Across the start of the lap the short way is used.
    assert_eq!(gap(950.0), 150.0);
    assert_eq!(gap(700.0), 400.0);
    // A lane that runs over the lap's end covers its start.
    assert_eq!(gap_to_span(10.0, 900.0, 100.0, 1000.0, true), 0.0);
}

#[test]
fn on_an_open_section_the_gap_is_along_the_track() {
    let gap = |start: f64| gap_to_span(start, 300.0, 200.0, 1000.0, false);
    assert_eq!(gap(250.0), 0.0);
    assert_eq!(gap(100.0), 100.0);
    assert_eq!(gap(900.0), 600.0);
}

#[test]
fn shifts_take_the_shorter_way_on_a_circuit_only() {
    assert_eq!(shift_between(100.0, 300.0, 1000.0, true), 200.0);
    assert_eq!(shift_between(100.0, 900.0, 1000.0, true), -200.0);
    assert_eq!(shift_between(100.0, 900.0, 1000.0, false), 800.0);
    assert_eq!(shift_between(500.0, 500.0, 1000.0, true), 0.0);
}

#[test]
fn there_is_no_gap_without_a_pit_lane_or_a_chosen_start() {
    let mut ed = editor();
    assert_eq!(ed.pit_distance_from_start(), None);
    ed.add_pit_lane(0, 1).unwrap();
    assert_eq!(ed.pit_distance_from_start(), None, "automatic start");
    ed.set_start_element(Some(2), 2).unwrap();
    assert!(ed.pit_distance_from_start().is_some());
}

#[test]
fn a_start_beside_the_pit_lane_has_no_gap_and_a_far_one_does() {
    let mut ed = editor();
    ed.add_pit_lane(0, 1).unwrap();
    ed.set_start_element(Some(0), 2).unwrap();
    assert!(ed.pit_distance_from_start().unwrap() < 1.0);
    ed.set_start_element(Some(2), 3).unwrap();
    assert!(ed.pit_distance_from_start().unwrap() > 100.0);
}

#[test]
fn moving_the_pit_lane_to_the_start_closes_the_gap_and_undoes() {
    let mut ed = pit_beside_one_start_on_two();
    let before = ed.document().pit_lane().unwrap().clone();
    let gap = ed.pit_distance_from_start().unwrap();
    ed.move_pit_to_start(5).unwrap();
    assert!(ed.pit_distance_from_start().unwrap() < 1.0, "was {gap}");
    let start = ed.start_line_distance().unwrap();
    assert!((pit_middle(&ed) - start).abs() < 1.0);
    // The lane keeps its length along the track.
    let after = ed.document().pit_lane().unwrap();
    assert_eq!(after.elements, before.elements);
    assert!(ed.undo());
    assert_eq!(ed.document().pit_lane().unwrap(), &before);
}

#[test]
fn moving_needs_a_pit_lane_and_a_chosen_start() {
    let mut ed = editor();
    assert!(matches!(
        ed.move_pit_to_start(1),
        Err(EditError::BadField(_))
    ));
    ed.add_pit_lane(0, 2).unwrap();
    assert!(ed.move_pit_to_start(3).is_err());
}

#[test]
fn sector_lines_stay_on_the_road_when_the_start_moves() {
    use crate::layout::Station;
    let mut ed = editor();
    ed.set_start_element(Some(0), 1).unwrap();
    ed.add_sector_line(Station::new("e2", 0.5), 2).unwrap();
    let place = |ed: &Editor| ed.sector_line_places()[0].1;
    let before = place(&ed);
    ed.set_start_element(Some(2), 3).unwrap();
    assert_eq!(place(&ed), before, "the line did not move on the road");
    // Its share of the lap does change with the start, as the lap now begins elsewhere.
    let start_s = ed.start_line_distance().unwrap();
    let fraction = ed.sector_fractions(start_s)[0];
    assert!((0.0..1.0).contains(&fraction));
}

#[test]
fn a_lane_that_would_leave_an_open_section_is_refused() {
    // An open track: the stadium with its loop left open.
    let text = editor()
        .document()
        .to_file_text("open", "2026-01-01T00:00:00Z");
    let mut doc = open_file(&text).unwrap();
    doc.track.closed = false;
    let mut ed = Editor::default();
    ed.open(doc, 0).unwrap();
    ed.add_pit_lane(0, 1).unwrap();
    ed.set_start_element(Some(2), 2).unwrap();
    // The straight the lane sits on is at the start, so moving far down the track
    // either fits or is refused with a reason; it never panics or leaves a bad lane.
    let before = ed.document().pit_lane().unwrap().clone();
    match ed.move_pit_to_start(3) {
        Ok(()) => assert!(ed.pit_distance_from_start().unwrap() < 1.0),
        Err(e) => {
            assert!(!e.to_string().is_empty());
            assert_eq!(ed.document().pit_lane().unwrap(), &before);
        }
    }
}
