//! Unit tests for the run of straights the start line slides along.

use super::*;
use crate::editor::ElementKind;
use serde_json::json;

/// Three 100 m straights in a row (the default straight, corner, straight with the
/// corner made a straight), all of them open for choosing.
fn three_straights() -> Editor {
    let mut editor = Editor::default();
    editor.change_kind(1, ElementKind::Straight, 0).unwrap();
    for index in 0..3 {
        editor.set_field(index, "lengthM", json!(100.0), 0).unwrap();
    }
    editor
}

#[test]
fn a_run_spans_the_neighbouring_straights() {
    let elements = Editor::default().document().track().elements.clone();
    // Straight, corner, straight: each straight is a run of its own.
    assert_eq!(straight_run(&elements, 0), 0..=0);
    assert_eq!(straight_run(&elements, 2), 2..=2);
    let editor = three_straights();
    let elements = &editor.document().track().elements;
    for at in 0..3 {
        assert_eq!(straight_run(elements, at), 0..=2, "from element {at}");
    }
}

#[test]
fn the_run_follows_the_chosen_element() {
    let mut editor = three_straights();
    assert_eq!(editor.document().start_run(), None);
    assert!(!editor.document().in_start_run(0));
    assert_eq!(editor.start_straight(), None);
    editor.set_start_element(Some(1), 0).unwrap();
    assert_eq!(editor.document().start_run(), Some(0..=2));
    assert!(editor.document().in_start_run(0) && editor.document().in_start_run(2));
    assert!(!editor.document().in_start_run(3));
}

#[test]
fn the_straight_is_as_long_as_the_whole_run() {
    let mut editor = three_straights();
    editor.set_start_element(Some(2), 0).unwrap();
    let (start, length) = editor.start_straight().expect("chosen");
    assert!(start.abs() < 1e-9);
    assert!((length - 300.0).abs() < 1e-6, "{length}");
    // A run that starts later begins at its first element.
    editor.change_kind(0, ElementKind::Corner, 1).unwrap();
    editor.set_start_element(Some(2), 2).unwrap();
    let (start, length) = editor.start_straight().expect("chosen");
    assert!((start - editor.layout().element_starts[1]).abs() < 1e-9);
    assert!((length - 200.0).abs() < 1e-6, "{length}");
}

#[test]
fn the_line_slides_along_every_element_of_the_run() {
    let mut editor = three_straights();
    editor.set_start_element(Some(0), 0).unwrap();
    // 250 m is in the third element, past the end of the chosen first one.
    editor.set_start_line(250.0, 10).unwrap();
    assert_eq!(editor.document().start_line_m(), Some(250.0));
    let line = editor.start_line_distance().expect("fits");
    assert!((line - 250.0).abs() < 1e-6, "{line}");
    // Choosing another element of the same run keeps the line where it is.
    editor.set_start_element(Some(2), 20).unwrap();
    assert_eq!(editor.document().start_line_m(), Some(250.0));
    // Past the whole run clamps to its end.
    editor.set_start_line(1e6, 30).unwrap();
    assert!((editor.document().start_line_m().unwrap() - 300.0).abs() < 1e-6);
}

#[test]
fn export_fits_the_markers_to_the_combined_length() {
    let mut editor = three_straights();
    // Each element alone is too short for the whole grid; all three together are not.
    editor.set_start_element(Some(0), 0).unwrap();
    let wanted = editor.document().wanted_markers();
    let fit = editor.start_fit().unwrap().unwrap();
    assert_eq!(fit.markers, wanted, "the 300 m run holds the whole grid");
    let at = editor.export_start().unwrap().unwrap();
    assert_eq!(at.markers, wanted);
}

#[test]
fn run_around_is_the_straights_run_or_just_a_corner() {
    let editor = three_straights();
    assert_eq!(editor.document().run_around(1), 0..=2);
    // A corner is its own run, and so is an index past the end.
    let plain = Editor::default();
    assert_eq!(plain.document().run_around(1), 1..=1);
    assert_eq!(plain.document().run_around(9), 9..=9);
}
