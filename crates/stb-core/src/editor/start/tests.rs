//! Unit tests for choosing the start/finish straight.

use super::*;
use crate::editor::{ElementKind, open_file};
use crate::layout::build_layout;

/// The default document: straight, corner, straight.
fn doc() -> Document {
    Document::default()
}

#[test]
fn placement_is_automatic_until_a_straight_is_chosen() {
    let mut d = doc();
    assert_eq!(d.start_element(), None);
    d.set_start_element(Some(2)).expect("straight");
    assert_eq!(d.start_element(), Some(2));
    d.set_start_element(None).expect("clear");
    assert_eq!(d.start_element(), None);
}

#[test]
fn only_existing_straights_can_be_chosen() {
    let mut d = doc();
    assert!(matches!(
        d.set_start_element(Some(1)),
        Err(EditError::BadField(_))
    ));
    assert_eq!(
        d.set_start_element(Some(9)),
        Err(EditError::NoSuchElement(9))
    );
    assert_eq!(d.start_element(), None, "a refused choice changes nothing");
}

#[test]
fn the_choice_follows_its_straight_and_lapses_when_it_is_gone() {
    let mut d = doc();
    d.set_start_element(Some(2)).expect("straight");
    // Adding in front moves the straight along; the choice follows it.
    d.prepend(ElementKind::Corner).expect("prepend");
    assert_eq!(d.start_element(), Some(3));
    // As a corner it does not count; as a straight again it does.
    d.change_kind(3, ElementKind::Corner).expect("corner");
    assert_eq!(d.start_element(), None);
    d.change_kind(3, ElementKind::Straight).expect("straight");
    assert_eq!(d.start_element(), Some(3));
    d.remove(3).expect("remove");
    assert_eq!(d.start_element(), None);
}

#[test]
fn the_choice_is_saved_and_reopened() {
    let mut d = doc();
    d.set_start_element(Some(2)).expect("straight");
    let text = d.to_file_text("Pinned", "2026-12-15T00:00:00Z");
    assert!(text.contains(START_FIELD));
    let reopened = open_file(&text).expect("opens");
    assert_eq!(reopened.start_element(), Some(2));
    // Nothing chosen writes nothing.
    assert!(!doc().to_file_text("Auto", "now").contains(START_FIELD));
}

#[test]
fn only_a_non_empty_string_is_read_as_the_start() {
    let mut extras = Map::new();
    assert_eq!(take_start(&mut extras), None);
    for bad in [json!(3), json!("")] {
        extras.insert(START_FIELD.to_owned(), bad);
        assert_eq!(take_start(&mut extras), None);
        assert!(extras.is_empty(), "the field is taken either way");
    }
    extras.insert(START_FIELD.to_owned(), json!("e3"));
    assert_eq!(take_start(&mut extras).as_deref(), Some("e3"));
}

#[test]
fn the_span_covers_the_chosen_straight() {
    let mut d = doc();
    let layout = build_layout(d.track()).expect("builds");
    assert_eq!(start_span(&d, &layout), None);
    d.set_start_element(Some(2)).expect("straight");
    let (from, to) = start_span(&d, &layout).expect("chosen");
    assert!((from - layout.element_starts[2]).abs() < 1e-9);
    assert!(
        (to - layout.length_m).abs() < 1e-9,
        "the last element ends the layout"
    );
}

#[test]
fn choosing_in_the_editor_is_one_undo_step_and_moves_nothing() {
    let mut editor = Editor::default();
    let before = editor.layout().clone();
    editor.set_start_element(Some(0), 0).expect("straight");
    assert_eq!(editor.document().start_element(), Some(0));
    assert_eq!(editor.layout(), &before);
    assert!(editor.undo());
    assert_eq!(editor.document().start_element(), None);
    assert!(editor.set_start_element(Some(1), 5).is_err());
}
