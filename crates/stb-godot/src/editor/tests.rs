//! Unit tests for the editor state.

use super::*;
use stb_core::layout::ElementSpec;

/// The kinds in the editor's layout, in order.
fn kinds(editor: &Editor) -> Vec<ElementKind> {
    editor
        .track()
        .elements
        .iter()
        .map(ElementKind::of)
        .collect()
}

/// A square of four straights and four 90° corners, built through the editor.
fn square() -> Editor {
    let mut editor = Editor::default();
    editor.set_field(1, Field::TurnDeg, 90.0, 0).unwrap();
    editor.select(Some(2));
    for _ in 0..3 {
        editor.add(ElementKind::Corner);
        let at = editor.selected().unwrap();
        editor.set_field(at, Field::TurnDeg, 90.0, 0).unwrap();
        editor.add(ElementKind::Straight);
    }
    editor.remove(editor.selected().unwrap()).unwrap();
    editor
}

#[test]
fn starts_with_a_straight_corner_straight() {
    use ElementKind::{Corner, Straight};
    let editor = Editor::default();
    assert_eq!(kinds(&editor), vec![Straight, Corner, Straight]);
    assert!(editor.layout().is_ok());
    assert_eq!(editor.selected(), None);
    assert!(!editor.can_undo() && !editor.can_redo());
}

#[test]
fn adds_after_the_selection_or_at_the_end() {
    let mut editor = Editor::default();
    editor.add(ElementKind::Chicane);
    assert_eq!(editor.selected(), Some(3));
    editor.select(Some(0));
    editor.add(ElementKind::Corner);
    assert_eq!(editor.selected(), Some(1));
    assert_eq!(kinds(&editor)[1], ElementKind::Corner);
    // A new element takes the exit width of the one before it.
    editor.set_field(1, Field::WidthChange, 1.0, 0).unwrap();
    editor.add(ElementKind::Straight);
    assert!((editor.track().elements[2].width_m() - START_WIDTH_M * 1.3).abs() < 1e-9);
}

#[test]
fn selection_ignores_bad_indexes() {
    let mut editor = Editor::default();
    editor.select(Some(7));
    assert_eq!(editor.selected(), None);
}

#[test]
fn removal_keeps_the_minimum_and_the_selection() {
    let mut editor = Editor::default();
    editor.select(Some(2));
    editor.remove(0).unwrap();
    assert_eq!(editor.selected(), Some(1));
    editor.select(Some(0));
    editor.remove(1).err().unwrap();
    editor.add(ElementKind::Straight);
    editor.select(Some(0));
    editor.remove(2).unwrap();
    assert_eq!(editor.selected(), Some(0));
    editor.add(ElementKind::Straight);
    editor.remove(1).unwrap();
    assert_eq!(editor.selected(), None);
    assert!(editor.remove(9).is_err());
}

#[test]
fn type_changes_remember_settings() {
    let mut editor = Editor::default();
    editor.set_field(1, Field::TurnDeg, 33.0, 0).unwrap();
    editor.change_kind(1, ElementKind::Chicane).unwrap();
    editor.change_kind(1, ElementKind::Chicane).unwrap();
    editor.change_kind(1, ElementKind::Corner).unwrap();
    assert_eq!(
        fields::get(&editor.track().elements[1], Field::TurnDeg),
        Some(33.0)
    );
    assert!(editor.change_kind(5, ElementKind::Corner).is_err());
}

#[test]
fn a_slider_drag_is_one_undo_step() {
    let mut editor = Editor::default();
    for (t, deg) in [(0, 100.0), (100, 110.0), (200, 130.0)] {
        editor.set_field(1, Field::TurnDeg, deg, t).unwrap();
    }
    editor.undo();
    assert_eq!(
        fields::get(&editor.track().elements[1], Field::TurnDeg),
        Some(120.0)
    );
    editor.redo();
    assert_eq!(
        fields::get(&editor.track().elements[1], Field::TurnDeg),
        Some(130.0)
    );
    // Nothing more to redo; bad fields and indexes change nothing.
    editor.redo();
    assert!(editor.set_field(1, Field::Length, 5.0, 0).is_err());
    assert!(editor.set_field(9, Field::Width, 5.0, 0).is_err());
}

#[test]
fn lengths_return_to_auto() {
    let mut editor = Editor::default();
    editor.set_field(0, Field::Length, 50.0, 0).unwrap();
    editor.reset_length(0).unwrap();
    editor.reset_length(0).unwrap();
    assert!(fields::length_is_auto(&editor.track().elements[0]));
    assert!(editor.reset_length(9).is_err());
    editor.undo();
    assert!(!fields::length_is_auto(&editor.track().elements[0]));
}

#[test]
fn whole_track_width() {
    let mut editor = Editor::default();
    editor.set_all_widths(12.0, 0).unwrap();
    assert!(editor.track().elements.iter().all(|e| e.width_m() == 12.0));
    assert!(editor.set_all_widths(f64::NAN, 0).is_err());
}

#[test]
fn a_square_closes_and_opens() {
    let mut editor = square();
    assert_eq!(editor.track().elements.len(), 8);
    assert!(preview::loop_state(editor.layout().unwrap()).can_close);
    editor.set_closed(true);
    editor.set_closed(true);
    assert!(editor.layout().unwrap().closed);
    editor.set_closed(false);
    assert!(!editor.layout().unwrap().closed);
}

#[test]
fn undo_drops_a_selection_that_no_longer_exists() {
    let mut editor = Editor::default();
    editor.add(ElementKind::Straight);
    editor.undo();
    assert_eq!(editor.selected(), None);
    // Undo with nothing left does nothing.
    editor.undo();
    assert_eq!(editor.track().elements.len(), 3);
}

#[test]
fn files_load_and_save() {
    let mut editor = square();
    editor.set_closed(true);
    let text = editor.save_text();
    let mut other = Editor::default();
    other.select(Some(0));
    other.load(&text).unwrap();
    assert_eq!(other.track(), editor.track());
    assert_eq!(other.selected(), None);
    other.undo();
    assert_eq!(other.track().elements.len(), 3);
    assert!(other.load("{}").is_err());
    let one = r#"{"format":"stb-track","version":2,"track":{"elements":[{"kind":"straight","widthM":8}]}}"#;
    assert!(other.load(one).is_err());
}

#[test]
fn unbuildable_layouts_report_why() {
    let mut track = Editor::default().track().clone();
    if let ElementSpec::Straight(s) = &mut track.elements[0] {
        s.width_m = f64::NAN;
    }
    let editor = Editor::with_track(track);
    assert!(editor.layout().is_err());
}
