//! Unit tests for the automatic start/finish (T-157).

use super::*;
use crate::editor::open_file;
use serde_json::json;

/// A closed rectangle: 200 m, 300 m, 200 m and 300 m straights joined by left 90 degree
/// corners, so the first 300 m straight (element 2) is the first of the longest.
const RECTANGLE: &str = r#"{"format": "stb-track", "version": 2, "track": {"closed": true, "elements": [
    {"kind": "straight", "widthM": 10, "lengthM": 200},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 90,
      "radiusChange": 0, "widthChange": 0, "apexType": "single"},
    {"kind": "straight", "widthM": 10, "lengthM": 300},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 90,
      "radiusChange": 0, "widthChange": 0, "apexType": "single"},
    {"kind": "straight", "widthM": 10, "lengthM": 200},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 90,
      "radiusChange": 0, "widthChange": 0, "apexType": "single"},
    {"kind": "straight", "widthM": 10, "lengthM": 300},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 90,
      "radiusChange": 0, "widthChange": 0, "apexType": "single"}]}}"#;

/// An editor holding `json`.
fn editor_with(json: &str) -> Editor {
    let mut editor = Editor::default();
    editor.open(open_file(json).unwrap(), 0).unwrap();
    editor
}

#[test]
fn the_longest_run_holds_the_automatic_start() {
    let editor = editor_with(RECTANGLE);
    assert!(editor.layout().closed);
    // Of the two longest, the first.
    assert_eq!(editor.auto_start_run().expect("closed circuit").first, 2);
    // Open sections and chosen straights have no automatic run.
    assert_eq!(Editor::default().auto_start_run(), None);
    let mut chosen = editor_with(RECTANGLE);
    chosen.set_start_element(Some(0), 0).unwrap();
    assert_eq!(chosen.auto_start_run(), None);
}

#[test]
fn best_run_is_the_longest_then_the_straightest_then_the_first() {
    let run = |first| Run::single(first, 9);
    assert_eq!(best_run(std::iter::empty()), None);
    // Clearly longer wins, whatever it bends.
    let scored = [(run(0), 200.0, 0.0), (run(1), 300.0, 15.0)];
    assert_eq!(best_run(scored.into_iter()), Some(run(1)));
    // As long (within the tie): the straighter wins.
    let scored = [(run(0), 300.0, 8.0), (run(1), 300.0 - RUN_TIE_M / 2.0, 0.0)];
    assert_eq!(best_run(scored.into_iter()), Some(run(1)));
    // As long and as straight: the first stays.
    let scored = [
        (run(0), 300.0, 0.0),
        (run(1), 300.0, 0.0),
        (run(2), 100.0, 0.0),
    ];
    assert_eq!(best_run(scored.into_iter()), Some(run(0)));
}

#[test]
fn the_automatic_start_stays_on_its_straight_when_the_grid_changes() {
    let mut editor = editor_with(RECTANGLE);
    let (first_s, fit) = editor.auto_start_fit().expect("fits");
    assert_eq!(fit.markers, editor.start_wanted());
    let (start, length) = editor.run_span(editor.auto_start_run().unwrap()).unwrap();
    assert!(first_s > start && first_s < start + length);
    // A grid too big for the long straight still uses it, with fewer slots.
    editor.set_grid_setting("slots", json!(24), 0).unwrap();
    editor.set_grid_setting("boxes", json!(24), 0).unwrap();
    let (line_s, fit) = editor.auto_start_fit().unwrap();
    assert!(line_s > start && line_s < start + length, "{line_s}");
    assert!(fit.markers.grid_slots < 24);
    // So does a small one.
    editor.set_grid_setting("slots", json!(2), 0).unwrap();
    let (line_s, _) = editor.auto_start_fit().unwrap();
    assert!(line_s > start && line_s < start + length, "{line_s}");
}

#[test]
fn no_automatic_fit_when_every_run_is_too_short() {
    let short = RECTANGLE
        .replace("\"lengthM\": 200", "\"lengthM\": 10")
        .replace("\"lengthM\": 300", "\"lengthM\": 10");
    let editor = editor_with(&short);
    assert!(editor.auto_start_run().is_some());
    assert_eq!(editor.auto_start_fit(), None);
}
