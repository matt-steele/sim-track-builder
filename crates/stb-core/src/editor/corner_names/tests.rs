//! Unit tests for corner names (T-041).

use super::*;
use crate::editor::{Document, FileMeta, open_file};
use crate::export::ExportSpec;
use crate::pit::test_support::{ids, stadium_spec};

/// An editor holding the stadium, opened at time 0.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

#[test]
fn a_name_is_trimmed_cut_and_cleaned() {
    assert_eq!(
        clean_corner_name("  Corkscrew \n"),
        Some("Corkscrew".to_owned())
    );
    assert_eq!(clean_corner_name("A\nB"), Some("A B".to_owned()));
    assert_eq!(clean_corner_name("   "), None);
    let long = "x".repeat(MAX_CORNER_NAME_CHARS + 10);
    assert_eq!(
        clean_corner_name(&long).unwrap().chars().count(),
        MAX_CORNER_NAME_CHARS
    );
    // A name cut at a space does not end in one.
    let spaced = format!("{} y", "x".repeat(MAX_CORNER_NAME_CHARS - 1));
    assert_eq!(
        clean_corner_name(&spaced),
        Some("x".repeat(MAX_CORNER_NAME_CHARS - 1))
    );
}

#[test]
fn naming_an_element_sets_reads_and_clears_it() {
    let mut doc = Document::default();
    assert_eq!(doc.corner_name(1), None);
    doc.set_corner_name(1, " Andretti Hairpin ").unwrap();
    assert_eq!(doc.corner_name(1), Some("Andretti Hairpin"));
    doc.set_corner_name(1, "").unwrap();
    assert_eq!(doc.corner_name(1), None);
    assert_eq!(
        doc.set_corner_name(9, "x"),
        Err(EditError::NoSuchElement(9))
    );
}

#[test]
fn names_save_and_reopen_and_unnamed_tracks_leave_the_field_out() {
    let mut doc = Document::default();
    assert!(
        !doc.to_file_text("t", "2026-01-01T00:00:00Z")
            .contains(CORNER_NAMES_FIELD)
    );
    doc.set_corner_name(1, "Corkscrew").unwrap();
    let text = doc.to_file_text("t", "2026-01-01T00:00:00Z");
    let back = open_file(&text).unwrap();
    assert_eq!(back.corner_name(1), Some("Corkscrew"));
}

#[test]
fn names_for_missing_elements_or_bad_values_are_ignored() {
    let mut extras = Map::new();
    extras.insert(
        CORNER_NAMES_FIELD.to_owned(),
        json!({"e1": "Keep", "gone": "Drop", "e2": 5, "e3": "  "}),
    );
    let names = take_corner_names(
        &mut extras,
        &["e1".to_owned(), "e2".to_owned(), "e3".to_owned()],
    );
    assert_eq!(names.len(), 1);
    assert_eq!(names["e1"], "Keep");
    // A field that is not an object is left as it was.
    let mut odd = Map::new();
    odd.insert(CORNER_NAMES_FIELD.to_owned(), json!([1]));
    assert!(take_corner_names(&mut odd, &[]).is_empty());
    assert!(odd.contains_key(CORNER_NAMES_FIELD));
}

#[test]
fn a_name_goes_with_its_element_when_it_is_removed() {
    let mut doc = Document::default();
    doc.set_corner_name(1, "Gone").unwrap();
    doc.remove(1).unwrap();
    assert!(doc.corner_names.is_empty());
}

#[test]
fn editor_naming_is_one_undo_step_per_element_and_a_repeat_records_nothing() {
    let mut ed = editor();
    ed.set_corner_name(1, "Co", 1_000).unwrap();
    ed.set_corner_name(1, "Corkscrew", 1_010).unwrap();
    assert_eq!(ed.document().corner_name(1), Some("Corkscrew"));
    ed.set_corner_name(1, "Corkscrew", 9_000).unwrap();
    assert!(ed.undo());
    assert_eq!(ed.document().corner_name(1), None);
}

#[test]
fn a_name_follows_its_element_through_reversal() {
    let mut ed = editor();
    let last = ed.document().ids().len() - 1;
    ed.set_corner_name(0, "First", 1_000).unwrap();
    ed.reverse_direction(2_000).unwrap();
    assert_eq!(ed.document().corner_name(last), Some("First"));
}

#[test]
fn lap_sections_are_shares_of_the_lap_from_the_start_line_in_lap_order() {
    let mut ed = editor();
    ed.set_corner_name(2, "Later", 1_000).unwrap();
    ed.set_corner_name(0, "Earlier", 1_001).unwrap();
    let parts = ed.lap_sections(0.0);
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].text, "Earlier");
    assert!(parts[0].start == 0.0 && parts[0].end > 0.0);
    assert!(parts[0].end <= parts[1].start && parts[1].end <= 1.0);
    // From 10 m into the first element, that element runs over the start line.
    let lap = ed.layout().length_m;
    let wrapped = ed.lap_sections(10.0);
    let first = wrapped.iter().find(|p| p.text == "Earlier").unwrap();
    assert!((first.start - (lap - 10.0) / lap).abs() < 1e-12);
    assert!(first.end < first.start);
}

#[test]
fn an_element_ending_on_the_start_line_ends_the_lap() {
    let mut ed = editor();
    let last = ed.document().ids().len() - 1;
    ed.set_corner_name(last, "Final", 1_000).unwrap();
    let parts = ed.lap_sections(ed.layout().length_m);
    assert!((parts[0].end - 1.0).abs() < f64::EPSILON);
    assert!(parts[0].start < 1.0);
}

#[test]
fn export_writes_sections_ini_only_when_corners_are_named() {
    let mut ed = editor();
    let mut spec = ExportSpec::new("names");
    spec.texture_side = 16;
    let plain = ed.build_export(&spec).unwrap();
    assert!(plain.files.get("data/sections.ini").is_none());
    ed.set_corner_name(1, "Turn One", 1_000).unwrap();
    let named = ed.build_export(&spec).unwrap();
    let text = String::from_utf8(named.files.get("data/sections.ini").unwrap().to_vec()).unwrap();
    assert!(text.contains("TEXT=Turn One\r\n") && text.starts_with("[SECTION_0]"));
}

#[test]
fn an_embedded_save_reopens_as_the_same_named_track() {
    let mut ed = editor();
    ed.set_corner_name(1, "Corkscrew", 1_000).unwrap();
    let mut spec = ExportSpec::new("again");
    spec.texture_side = 16;
    let mut built = ed.build_export(&spec).unwrap();
    assert!(built.files.get("again.stbtrack").is_none());
    built.embed_source(ed.document().to_file_text("", "2026-01-01T00:00:00Z"));
    let bytes = built.files.get("again.stbtrack").unwrap();
    let back = open_file(std::str::from_utf8(bytes).unwrap()).unwrap();
    assert_eq!(back.corner_name(1), Some("Corkscrew"));
    assert_eq!(back.ids(), ed.document().ids());
}

#[test]
fn neighbours_with_one_name_become_one_section() {
    let mut ed = editor();
    ed.set_corner_name(0, "Same", 1_000).unwrap();
    ed.set_corner_name(1, "Same", 1_001).unwrap();
    ed.set_corner_name(3, "Same", 1_002).unwrap();
    let parts = ed.lap_sections(0.0);
    // Elements 0 and 1 touch; element 3 does not touch them.
    assert_eq!(parts.len(), 2);
    assert!(parts[0].end > parts[0].start && parts[0].end <= parts[1].start);
}
