//! Unit tests for the run of straights the start line slides along.

use super::*;
use crate::editor::ElementKind;
use crate::editor::run_holding;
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
    assert_eq!(
        run_holding(&elements, false, 0),
        Run::single(0, elements.len())
    );
    assert_eq!(
        run_holding(&elements, false, 2),
        Run::single(2, elements.len())
    );
    let editor = three_straights();
    let elements = &editor.document().track().elements;
    for at in 0..3 {
        let run = run_holding(elements, false, at);
        assert_eq!((run.first, run.count), (0, 3), "from element {at}");
    }
}

#[test]
fn the_run_follows_the_chosen_element() {
    let mut editor = three_straights();
    assert_eq!(editor.document().start_run(), None);
    assert!(!editor.document().in_start_run(0));
    assert_eq!(editor.start_straight(), None);
    editor.set_start_element(Some(1), 0).unwrap();
    let run = editor.document().start_run().expect("chosen");
    assert_eq!((run.first, run.count), (0, 3));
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
    let run = editor.document().run_around(1);
    assert_eq!((run.first, run.count), (0, 3));
    // A corner is its own run, and so is an index past the end.
    let plain = Editor::default();
    let total = plain.document().ids().len();
    assert_eq!(plain.document().run_around(1), Run::single(1, total));
    assert_eq!(plain.document().run_around(9), Run::single(9, total));
}

#[test]
fn run_span_covers_every_element_of_the_run() {
    let editor = three_straights();
    let run = editor.document().run_around(0);
    let (start, length) = editor.run_span(run).expect("on the track");
    assert!(
        start.abs() < 1e-9 && (length - 300.0).abs() < 1e-6,
        "{start} {length}"
    );
    let total = editor.document().ids().len();
    assert_eq!(editor.run_span(Run::single(total + 5, total)), None);
}

#[test]
fn along_run_and_on_run_count_round_a_circuit() {
    let mut editor = three_straights();
    editor.auto_close(0).unwrap();
    assert!(editor.layout().closed);
    let layout = editor.layout();
    let total = editor.document().ids().len();
    // A run starting on the last element, wrapping onto the first.
    let wrapped = Run {
        first: total - 1,
        count: 2,
        total,
    };
    let start = layout.element_starts[total - 1];
    let lap = layout.length_m;
    let along = editor.along_run(wrapped, 10.0);
    assert!((along - (lap - start + 10.0)).abs() < 1e-6, "{along}");
    assert!((editor.on_run(wrapped, along) - 10.0).abs() < 1e-6);
    // On an open section distances are not wrapped.
    let open = three_straights();
    assert!(!open.layout().closed);
    let first = Run::single(0, open.document().ids().len());
    assert!((open.along_run(first, -5.0) + 5.0).abs() < 1e-9);
    assert!((open.on_run(first, -5.0) + 5.0).abs() < 1e-9);
}

/// An open section with a front straight of two 150 m straights joined by an 8 degree
/// kink, then a hairpin and a back straight; auto-closed into a circuit.
fn kinked_circuit() -> Editor {
    const KINKED: &str = r#"{"format": "stb-file", "version": 1, "kind": "track", "name": "kinked",
      "createdAt": "2026-12-16T00:00:00Z", "scenario": {"format": "stb-track", "version": 2,
      "track": {"closed": false, "elements": [
        {"kind": "straight", "widthM": 12, "lengthM": 150, "id": "e0"},
        {"kind": "corner", "widthM": 12, "direction": "left", "tightness": 0, "turnDeg": 8,
          "radiusChange": 0, "widthChange": 0, "apexType": "single", "id": "e1"},
        {"kind": "straight", "widthM": 12, "lengthM": 150, "id": "e2"},
        {"kind": "corner", "widthM": 12, "direction": "left", "tightness": 0.5, "turnDeg": 172,
          "radiusChange": 0, "widthChange": 0, "apexType": "single", "id": "e3"},
        {"kind": "straight", "widthM": 12, "lengthM": 250, "id": "e4"}]}}}"#;
    let mut editor = Editor::default();
    editor
        .open(crate::editor::open_file(KINKED).unwrap(), 0)
        .unwrap();
    editor.auto_close(0).unwrap();
    editor
}

#[test]
fn a_kinked_straight_holds_the_whole_grid_and_exports() {
    let mut editor = kinked_circuit();
    editor.set_grid_setting("slots", json!(24), 0).unwrap();
    editor.set_grid_setting("boxes", json!(12), 0).unwrap();
    // Each straight alone is too short for 24 slots; the two across the kink are not.
    editor.set_start_element(Some(0), 0).unwrap();
    let run = editor.document().start_run().expect("chosen");
    assert_eq!((run.first, run.count), (0, 3));
    let fit = editor.start_fit().unwrap().unwrap();
    assert_eq!(fit.markers.grid_slots, 24);
    // Export accepts the gentle bend under the grid.
    let built = editor
        .build_export(&crate::export::ExportSpec::new("stb_kink"))
        .expect("exports");
    assert!(built.length_m > 0.0);
}

#[test]
fn the_line_stays_on_the_road_when_another_element_of_a_kinked_run_is_chosen() {
    let mut editor = kinked_circuit();
    editor.set_start_element(Some(0), 0).unwrap();
    // 200 m along the run is past the kink, in the second straight.
    editor.set_start_line(200.0, 10).unwrap();
    assert!((editor.start_line_on_run().unwrap() - 200.0).abs() < 1e-6);
    let before = editor.start_line_distance().unwrap();
    // The saved distance counts from the chosen straight's own plain straights.
    assert!((editor.line_anchor_s(2) - editor.layout().element_starts[2]).abs() < 1e-9);
    editor.set_start_element(Some(2), 20).unwrap();
    let after = editor.start_line_distance().unwrap();
    assert!((after - before).abs() < 1e-6, "{before} {after}");
    let saved = editor.document().start_line_m().unwrap();
    let run = editor.document().start_run().unwrap();
    assert!((editor.saved_line_m(run, 2, 200.0) - saved).abs() < 1e-6);
}

#[test]
fn placing_the_start_on_a_kink_chooses_its_runs_first_straight() {
    let mut editor = kinked_circuit();
    editor.place_start(1, 160.0, 0).unwrap();
    assert_eq!(editor.document().start_element(), Some(0));
    assert!((editor.start_line_on_run().unwrap() - 160.0).abs() < 1e-6);
    // A sharp corner outside any run is still refused.
    assert!(editor.place_start(3, 10.0, 10).is_err());
}

#[test]
fn start_wanted_counts_one_box_with_a_pit_lane() {
    let mut editor = kinked_circuit();
    let wanted = editor.document().wanted_markers();
    assert_eq!(editor.start_wanted(), wanted);
    editor.add_pit_lane(0, 0).unwrap();
    assert_eq!(editor.start_wanted().pit_boxes, 1);
    assert_eq!(editor.start_wanted().grid_slots, wanted.grid_slots);
}

/// A stadium whose lap origin is in the middle of the front straight: 150 m, a left
/// hairpin, 300 m, a left hairpin, 150 m. The two 150 m halves are one run over the origin.
fn split_stadium() -> Editor {
    const SPLIT: &str = r#"{"format": "stb-track", "version": 2, "track": {"closed": true, "elements": [
        {"kind": "straight", "widthM": 10, "lengthM": 150},
        {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
          "radiusChange": 0, "widthChange": 0, "apexType": "single"},
        {"kind": "straight", "widthM": 10, "lengthM": 300},
        {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
          "radiusChange": 0, "widthChange": 0, "apexType": "single"},
        {"kind": "straight", "widthM": 10, "lengthM": 150}]}}"#;
    let mut editor = Editor::default();
    editor
        .open(crate::editor::open_file(SPLIT).unwrap(), 0)
        .unwrap();
    assert!(editor.layout().closed);
    editor
}

#[test]
fn a_line_at_the_start_of_a_wrapping_run_stays_there() {
    let mut editor = split_stadium();
    editor.set_start_element(Some(4), 0).unwrap();
    let run = editor.document().start_run().unwrap();
    assert_eq!((run.first, run.count), (4, 2));
    // A line at 0 reads back as 0, never as the run's far end.
    editor.set_start_line(0.0, 10).unwrap();
    assert!(editor.start_line_on_run().unwrap().abs() < 1e-6);
    let start = editor.layout().element_starts[4];
    assert!(editor.along_run(run, start - 1e-9).abs() < 1e-6);
    assert!((editor.along_run(run, 10.0) - (editor.layout().length_m - start + 10.0)).abs() < 1e-6);
    // The line past the origin, in the first element, counts on from the run's start.
    editor.set_start_line(200.0, 20).unwrap();
    assert!((editor.start_line_on_run().unwrap() - 200.0).abs() < 1e-6);
    assert!((editor.start_line_distance().unwrap() - 50.0).abs() < 1e-6);
}

#[test]
fn reversing_keeps_the_line_on_a_wrapping_run() {
    let mut editor = split_stadium();
    editor.set_start_element(Some(4), 0).unwrap();
    editor.set_start_line(200.0, 10).unwrap();
    let before = editor.start_line_distance().unwrap();
    let (x, y) = editor.layout().point_at(before);
    editor.reverse_direction(20).unwrap();
    let after = editor.start_line_distance().unwrap();
    let (rx, ry) = editor.layout().point_at(after);
    assert!(
        (x - rx).hypot(y - ry) < 0.5,
        "moved from ({x}, {y}) to ({rx}, {ry})"
    );
}

#[test]
fn choosing_a_straight_with_other_plain_straights_drops_the_saved_line() {
    let mut editor = kinked_circuit();
    editor.set_start_element(Some(0), 0).unwrap();
    editor.set_start_line(40.0, 10).unwrap();
    // At document level a straight past the kink has its own plain straights, so the
    // saved distance would be stale: it is dropped rather than kept.
    let mut doc = editor.document().clone();
    doc.set_start_element(Some(2)).unwrap();
    assert_eq!(doc.start_line_m(), None);
    // The same straight keeps it.
    let mut same = editor.document().clone();
    same.set_start_element(Some(0)).unwrap();
    assert_eq!(same.start_line_m(), Some(40.0));
}
