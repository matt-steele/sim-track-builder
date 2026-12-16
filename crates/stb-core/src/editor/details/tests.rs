//! Unit tests for the parent module.
use super::*;
use crate::editor::{FileMeta, open_file};
use crate::pit::test_support::{ids, stadium_spec};

/// An editor holding the stadium, opened at time 0.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

#[test]
fn a_new_document_has_no_details() {
    assert!(editor().document().details().is_empty());
}

#[test]
fn a_detail_is_set_by_name_and_bad_ones_change_nothing() {
    let mut doc = Document::default();
    doc.set_detail("city", " Scarperia ").unwrap();
    assert_eq!(doc.details().city, "Scarperia");
    assert!(doc.set_detail("colour", "red").is_err());
    assert!(doc.set_detail("author", &"a".repeat(1000)).is_err());
    assert_eq!(doc.details().city, "Scarperia");
    assert!(doc.details().author.is_empty());
}

#[test]
fn details_undo_redo_and_typing_merges_into_one_step() {
    let mut ed = editor();
    // Typing "Rome" letter by letter, close together, is one step.
    for (i, text) in ["R", "Ro", "Rom", "Rome"].iter().enumerate() {
        ed.set_detail("city", text, 10 + i as u64).unwrap();
    }
    assert_eq!(ed.document().details().city, "Rome");
    assert!(ed.undo());
    assert!(ed.document().details().city.is_empty());
    assert!(ed.redo());
    assert_eq!(ed.document().details().city, "Rome");
}

#[test]
fn details_save_only_when_set_and_load_back() {
    let mut doc = Document::default();
    let plain = doc.to_file_text("t", "2026-01-01T00:00:00Z");
    assert!(!plain.contains(DETAILS_FIELD));
    doc.set_detail("author", "Me").unwrap();
    doc.set_detail("tags", "circuit, hilly").unwrap();
    let text = doc.to_file_text("t", "2026-01-01T00:00:00Z");
    let back = open_file(&text).unwrap();
    assert_eq!(back.details(), doc.details());
    // The field is the document's own, not left in the extras to be written twice.
    assert!(!back.meta.scenario_extras.contains_key(DETAILS_FIELD));
}

#[test]
fn unreadable_details_are_kept_as_an_extra_and_ignored() {
    let mut extras = Map::new();
    extras.insert(DETAILS_FIELD.to_owned(), json!({"tags": "not a list"}));
    assert!(take_details(&mut extras).is_empty());
    assert!(extras.contains_key(DETAILS_FIELD));
}

#[test]
fn the_export_target_is_set_without_an_undo_step_and_survives_undo() {
    let mut editor = editor();
    editor.set_detail("city", "Scarperia", 0).unwrap();
    editor.set_export_target("mugello", "/out").unwrap();
    assert_eq!(editor.document().details().export_id, "mugello");
    // Undoing the city leaves the target; there is no step for the target itself.
    assert!(editor.undo());
    assert_eq!(editor.document().details().city, "");
    assert_eq!(editor.document().details().export_folder, "/out");
    assert!(editor.redo());
    assert_eq!(editor.document().details().export_id, "mugello");
    // Too long a text is refused and changes nothing.
    assert!(editor.set_export_target("x", &"f".repeat(999)).is_err());
    assert_eq!(editor.document().details().export_id, "mugello");
}
