//! Unit tests for choosing the start/finish straight.

use super::*;
use crate::editor::{ElementKind, open_file};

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

#[test]
fn the_start_line_defaults_to_the_best_place_and_follows_drags() {
    let mut editor = Editor::default();
    assert_eq!(editor.start_fit(), None);
    assert_eq!(editor.start_line_distance(), None);
    assert!(matches!(editor.export_start(), Ok(None)));
    assert!(
        editor.set_start_line(10.0, 0).is_err(),
        "no straight chosen"
    );
    // Make the first straight 200 m and choose it: the line goes where all 12 fit.
    editor
        .set_field(0, "lengthM", serde_json::json!(200.0), 0)
        .unwrap();
    editor.set_start_element(Some(0), 5_000).unwrap();
    let fit = editor.start_fit().unwrap().unwrap();
    assert_eq!(fit.markers, editor.document().wanted_markers());
    assert!((editor.start_line_distance().unwrap() - fit.line_m).abs() < 1e-9);
    // Dragging it is one undo step and changes what fits.
    for (k, at) in [60.0, 40.0, 30.0].into_iter().enumerate() {
        editor.set_start_line(at, 10_000 + k as u64 * 100).unwrap();
    }
    assert_eq!(editor.document().start_line_m(), Some(30.0));
    let dragged = editor.export_start().unwrap().unwrap();
    assert!(dragged.markers.grid_slots < editor.document().wanted_markers().grid_slots);
    assert!(editor.undo());
    assert_eq!(editor.document().start_line_m(), None);
    assert!(editor.set_start_line(f64::NAN, 20_000).is_err());
    // Past the end clamps to the straight.
    editor.set_start_line(1e6, 30_000).unwrap();
    assert!((editor.document().start_line_m().unwrap() - 200.0).abs() < 1e-6);
}

#[test]
fn a_too_short_chosen_straight_is_an_export_error() {
    let mut editor = Editor::default();
    editor
        .set_field(0, "lengthM", serde_json::json!(30.0), 0)
        .unwrap();
    editor.set_start_element(Some(0), 5_000).unwrap();
    assert!(editor.start_fit().unwrap().is_err());
    assert_eq!(editor.start_line_distance(), None);
    assert!(editor.export_start().is_err());
}

#[test]
fn the_line_position_is_saved_and_reset_for_another_straight() {
    let mut d = doc();
    d.set_start_element(Some(2)).unwrap();
    d.start_line_m = Some(12.5);
    let reopened = open_file(&d.to_file_text("Line", "now")).unwrap();
    assert_eq!(reopened.start_line_m(), Some(12.5));
    // Choosing the same straight keeps it; another straight resets it.
    d.set_start_element(Some(2)).unwrap();
    assert_eq!(d.start_line_m(), Some(12.5));
    d.set_start_element(Some(0)).unwrap();
    assert_eq!(d.start_line_m(), None);
}

#[test]
fn only_a_finite_number_is_read_as_the_line_position() {
    let mut extras = Map::new();
    extras.insert(START_LINE_FIELD.to_owned(), json!("x"));
    assert_eq!(take_start_line(&mut extras), None);
    extras.insert(START_LINE_FIELD.to_owned(), json!(7.5));
    assert_eq!(take_start_line(&mut extras), Some(7.5));
}

/// An editor holding the default straight, corner, straight track.
fn editor() -> Editor {
    let mut ed = Editor::default();
    ed.open(doc(), 0).unwrap();
    ed
}

#[test]
fn place_start_chooses_the_straight_and_puts_the_line_in_one_step() {
    let mut ed = editor();
    ed.place_start(2, 20.0, 1_000).unwrap();
    assert_eq!(ed.document().start_element(), Some(2));
    assert_eq!(ed.document().start_line_m(), Some(20.0));
    // One step brings back automatic placement.
    assert!(ed.undo());
    assert_eq!(ed.document().start_element(), None);
}

#[test]
fn place_start_clamps_and_refuses_what_is_not_a_straight() {
    let mut ed = editor();
    ed.place_start(2, 1.0e9, 1_000).unwrap();
    let (_, length) = ed.start_straight().unwrap();
    assert!((ed.document().start_line_m().unwrap() - length).abs() < 1e-9);
    // Element 1 is the corner; 99 is past the end; NaN is not a place.
    assert!(ed.place_start(1, 5.0, 2_000).is_err());
    assert!(ed.place_start(99, 5.0, 2_000).is_err());
    assert!(ed.place_start(2, f64::NAN, 2_000).is_err());
    // The refused edits changed nothing.
    assert_eq!(ed.document().start_element(), Some(2));
}

#[test]
fn place_start_at_a_distance_picks_the_straight_there() {
    let mut ed = editor();
    // The default track's last element is a straight; a place 10 m into it.
    let start = ed.layout().element_starts[2];
    ed.place_start_at(start + 10.0, 1_000).unwrap();
    assert_eq!(ed.document().start_element(), Some(2));
    assert!((ed.document().start_line_m().unwrap() - 10.0).abs() < 1e-6);
    // A place on the corner, or no place at all, is refused.
    let corner = ed.layout().element_starts[1] + 5.0;
    assert!(ed.place_start_at(corner, 2_000).is_err());
    assert!(ed.place_start_at(f64::NAN, 2_000).is_err());
}
