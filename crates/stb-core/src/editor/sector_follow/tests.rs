//! Unit tests for automatic sector lines following the start (T-157).

use super::*;
use crate::editor::{Document, FileMeta};
use crate::pit::test_support::{ids, stadium_spec};

/// An editor holding the stadium (two long straights), opened at time 0.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

/// Each sector line's distance past the timing line, metres, in lap order.
fn past_timing(ed: &Editor) -> Vec<f64> {
    let mut past: Vec<f64> = ed
        .sector_line_places()
        .into_iter()
        .map(|(_, s)| ed.distance_from_timing(s))
        .collect();
    past.sort_by(f64::total_cmp);
    past
}

/// Whether the lines sit at a third and two thirds of the lap past the timing line.
fn at_thirds(ed: &Editor) -> bool {
    let lap = ed.layout().length_m;
    let past = past_timing(ed);
    past.len() == 2 && (past[0] - lap / 3.0).abs() < 0.5 && (past[1] - 2.0 * lap / 3.0).abs() < 0.5
}

#[test]
fn automatic_stations_and_lines_sit_at_the_thirds() {
    let ed = editor();
    assert_eq!(ed.automatic_sector_stations().unwrap().len(), 2);
    let lines = ed.automatic_sector_lines().unwrap();
    let ids: Vec<&str> = lines.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(ids, ["s1", "s2"]);
}

#[test]
fn lines_are_at_their_automatic_places_only_after_add_automatic_sectors() {
    let mut ed = editor();
    assert!(
        !ed.sectors_at_automatic_places(),
        "automatic timing has no lines"
    );
    ed.add_automatic_sectors(0).unwrap();
    assert!(ed.sectors_at_automatic_places());
    assert!(ed.sectors_to_follow().is_some());
    // A line moved by the user is no longer automatic.
    ed.move_sector_line("s1", Station::new("e1", 0.5), 10)
        .unwrap();
    assert!(!ed.sectors_at_automatic_places());
    assert_eq!(ed.sectors_to_follow(), None);
}

#[test]
fn automatic_lines_follow_the_start_line() {
    let mut ed = editor();
    ed.add_automatic_sectors(0).unwrap();
    // Choose the other straight: the start moves half a lap, and the lines with it.
    ed.set_start_element(Some(2), 10).unwrap();
    assert!(at_thirds(&ed), "{:?}", past_timing(&ed));
    // Dragging the line along it keeps them following, and the ids stay in lap order.
    ed.set_start_line(40.0, 20).unwrap();
    assert!(at_thirds(&ed), "{:?}", past_timing(&ed));
    let first = ed.sector_line_places()[0].1;
    assert!(ed.distance_from_timing(first) < ed.layout().length_m / 2.0);
    // One undo puts the drag back, lines included.
    assert!(ed.undo());
    assert!(at_thirds(&ed));
}

#[test]
fn automatic_lines_follow_a_separate_timing_line() {
    let mut ed = editor();
    ed.add_automatic_sectors(0).unwrap();
    ed.set_timing_line(Station::new("e2", 0.25), 10).unwrap();
    assert!(at_thirds(&ed), "{:?}", past_timing(&ed));
}

#[test]
fn lines_the_user_moved_stay_put_when_the_start_moves() {
    let mut ed = editor();
    ed.add_automatic_sectors(0).unwrap();
    let moved = Station::new("e1", 0.5);
    ed.move_sector_line("s1", moved.clone(), 10).unwrap();
    let before = ed.document().sector_lines().unwrap().to_vec();
    ed.set_start_element(Some(2), 20).unwrap();
    assert_eq!(ed.document().sector_lines().unwrap(), before.as_slice());
}

#[test]
fn follow_timing_line_leaves_lines_the_edit_changed() {
    let mut ed = editor();
    ed.add_automatic_sectors(0).unwrap();
    let follow = ed.sectors_to_follow();
    // The lines no longer match what was taken before the "edit": nothing follows.
    ed.doc.set_sector_lines(Some(Vec::new())).unwrap();
    ed.follow_timing_line(follow);
    assert_eq!(ed.document().sector_lines().unwrap().len(), 0);
    // Nothing to follow does nothing.
    ed.follow_timing_line(None);
    assert_eq!(ed.document().sector_lines().unwrap().len(), 0);
}
