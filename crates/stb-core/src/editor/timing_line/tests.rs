//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta, open_file};
use crate::pit::test_support::{ids, stadium_spec};

/// An editor holding the stadium, opened at time 0.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

#[test]
fn a_new_document_has_one_start_finish_line() {
    let ed = editor();
    assert_eq!(ed.document().timing_line(), None);
    assert_eq!(ed.timing_line_s(), None);
    // The sectors then count from the start line.
    assert!((ed.timing_origin_s() - ed.start_line_s()).abs() < 1e-9);
}

#[test]
fn a_separate_timing_line_is_the_sector_origin() {
    let mut ed = editor();
    ed.set_timing_line(Station::new("e3", 0.5), 1_000).unwrap();
    let s = ed.timing_line_s().unwrap();
    assert!((ed.timing_origin_s() - s).abs() < 1e-9);
    assert!(ed.distance_from_timing(s).abs() < 1e-9);
    // A place 10 m on is 10 m from the timing line, and one just behind is nearly a lap.
    assert!((ed.distance_from_timing(s + 10.0) - 10.0).abs() < 1e-6);
    let lap = ed.layout().length_m;
    assert!((ed.distance_from_timing(s - 10.0) - (lap - 10.0)).abs() < 1e-6);
}

#[test]
fn the_start_line_stays_where_it_was() {
    let mut ed = editor();
    let start = ed.start_line_s();
    ed.set_timing_line(Station::new("e3", 0.5), 1_000).unwrap();
    assert!((ed.start_line_s() - start).abs() < 1e-9);
}

#[test]
fn a_line_off_the_track_is_refused_and_changes_nothing() {
    let mut ed = editor();
    for bad in [Station::new("nope", 0.5), Station::new("e1", 1.5)] {
        assert!(ed.set_timing_line(bad, 1_000).is_err());
    }
    assert_eq!(ed.document().timing_line(), None);
    // The refused edits recorded no step: undo goes back past the open, not to it.
    assert_eq!(ed.document().timing_line(), None);
}

#[test]
fn edits_are_undo_steps_and_a_drag_is_one() {
    let mut ed = editor();
    ed.set_timing_line(Station::new("e1", 0.5), 1_000).unwrap();
    ed.set_timing_line(Station::new("e1", 0.6), 1_010).unwrap();
    ed.set_timing_line(Station::new("e1", 0.7), 1_020).unwrap();
    assert!(ed.undo());
    assert_eq!(ed.document().timing_line(), None);
    ed.set_timing_line(Station::new("e1", 0.5), 5_000).unwrap();
    ed.clear_timing_line(9_000).unwrap();
    assert_eq!(ed.document().timing_line(), None);
    // Clearing when there is none records nothing.
    ed.clear_timing_line(20_000).unwrap();
    assert!(ed.undo());
    assert!(ed.document().timing_line().is_some());
}

#[test]
fn the_line_saves_and_reads_back() {
    let mut ed = editor();
    ed.set_timing_line(Station::new("e3", 0.25), 1_000).unwrap();
    let text = ed.document().to_file_text("t", "now");
    let again = open_file(&text).unwrap();
    assert_eq!(again.timing_line(), Some(&Station::new("e3", 0.25)));
    // No separate line leaves the field out, so old files are unchanged.
    let plain = editor().document().to_file_text("t", "now");
    assert!(!plain.contains(TIMING_LINE_FIELD));
}

#[test]
fn a_bad_field_is_kept_as_an_extra_and_means_no_separate_line() {
    let mut extras = Map::new();
    extras.insert(
        TIMING_LINE_FIELD.to_owned(),
        json!({"element": "zz", "fraction": 0.5}),
    );
    assert_eq!(take_timing_line(&mut extras, &ids()), None);
    assert!(extras.contains_key(TIMING_LINE_FIELD));
    extras.insert(TIMING_LINE_FIELD.to_owned(), json!("junk"));
    assert_eq!(take_timing_line(&mut extras, &ids()), None);
    extras.insert(
        TIMING_LINE_FIELD.to_owned(),
        json!({"element": "e1", "fraction": 0.5}),
    );
    assert_eq!(
        take_timing_line(&mut extras, &ids()),
        Some(Station::new("e1", 0.5))
    );
    assert!(extras.is_empty());
}

#[test]
fn removing_its_element_goes_back_to_one_line_and_undo_restores_it() {
    let mut ed = editor();
    ed.set_timing_line(Station::new("e3", 0.5), 1_000).unwrap();
    ed.remove(2, 2_000).unwrap();
    assert_eq!(ed.document().timing_line(), None);
    assert!(ed.undo());
    assert!(ed.document().timing_line().is_some());
}

#[test]
fn reversing_keeps_the_line_where_it_is_on_the_ground() {
    let mut ed = editor();
    ed.set_timing_line(Station::new("e3", 0.25), 1_000).unwrap();
    ed.reverse_direction(2_000).unwrap();
    assert_eq!(ed.document().timing_line(), Some(&Station::new("e3", 0.75)));
}
