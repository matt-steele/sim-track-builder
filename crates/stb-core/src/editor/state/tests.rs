//! Unit tests for the editor.

use super::*;
use crate::editor::anchor::Anchor;
use crate::editor::element::kind_of;
use crate::editor::presets::open_preset;
use crate::layout::{LayoutError, MAX_LAYOUT_LENGTH_M};
use serde_json::json;

/// Element count of the editor's document.
fn count(editor: &Editor) -> usize {
    editor.document().track().elements.len()
}

#[test]
fn starts_with_a_built_default_layout_and_no_selection() {
    let editor = Editor::default();
    assert_eq!(count(&editor), 3);
    assert!(editor.layout().length_m > 0.0);
    assert_eq!(editor.selected(), None);
    assert!(!editor.can_undo() && !editor.can_redo());
}

#[test]
fn adding_selects_the_new_element() {
    let mut editor = Editor::default();
    editor.append(ElementKind::Corner, 0).expect("append");
    assert_eq!(editor.selected(), Some(3));
    editor.prepend(ElementKind::Straight, 1).expect("prepend");
    assert_eq!(editor.selected(), Some(0));
    editor.insert(ElementKind::Chicane, 2, 2).expect("insert");
    assert_eq!(editor.selected(), Some(2));
    assert_eq!(count(&editor), 6);
}

#[test]
fn selection_follows_its_element_and_clears_when_it_goes() {
    let mut editor = Editor::default();
    editor.select(Some(2)).expect("select");
    editor.remove(0, 0).expect("remove");
    assert_eq!(editor.selected(), Some(1));
    editor.remove(1, 1).expect_err("minimum");
    editor.append(ElementKind::Straight, 2).expect("append");
    editor.select(Some(1)).expect("select");
    editor.remove(1, 3).expect("remove");
    assert_eq!(editor.selected(), None);
    assert!(editor.select(Some(9)).is_err());
    editor.select(None).expect("clear");
}

#[test]
fn every_edit_rebuilds_the_layout() {
    let mut editor = Editor::default();
    let before = editor.layout().length_m;
    editor
        .set_field(0, "lengthM", json!(200.0), 0)
        .expect("set");
    assert!(editor.layout().length_m > before + 100.0);
    editor
        .change_kind(1, ElementKind::Straight, 1)
        .expect("kind");
    assert!(
        editor
            .layout()
            .samples
            .iter()
            .all(|s| s.curvature.abs() < 1e-9)
    );
    editor.set_all_widths(15.0, 2).expect("widths");
    assert!(
        editor
            .layout()
            .samples
            .iter()
            .all(|s| (s.half_width - 7.5).abs() < 1e-9)
    );
}

#[test]
fn an_edit_that_breaks_the_layout_is_refused_and_changes_nothing() {
    let mut editor = Editor::default();
    let doc = editor.document().clone();
    let too_long = json!(MAX_LAYOUT_LENGTH_M * 2.0);
    let error = editor
        .set_field(0, "lengthM", too_long, 0)
        .expect_err("too long");
    assert!(matches!(error, EditError::Layout(LayoutError::TooLong(_))));
    assert_eq!(editor.document(), &doc);
    assert!(!editor.can_undo());
    assert!(editor.set_field(8, "widthM", json!(9), 0).is_err());
}

#[test]
fn undo_and_redo_restore_the_document_and_layout() {
    let mut editor = Editor::default();
    let length = editor.layout().length_m;
    editor.append(ElementKind::Straight, 0).expect("append");
    assert!(editor.undo());
    assert_eq!(count(&editor), 3);
    assert_eq!(editor.layout().length_m, length);
    assert_eq!(editor.selected(), None);
    assert!(editor.redo());
    assert_eq!(count(&editor), 4);
    assert!(!editor.redo());
    assert!(editor.undo() && !editor.undo());
}

#[test]
fn one_slider_drag_is_one_undo_step() {
    let mut editor = Editor::default();
    for (i, deg) in [100.0, 90.0, 80.0].into_iter().enumerate() {
        editor
            .set_field(1, "turnDeg", json!(deg), i as u64 * 100)
            .expect("set");
    }
    assert!(editor.undo());
    assert!(!editor.can_undo());
    // Setting the same value again records nothing.
    let mut same = Editor::default();
    same.set_field(1, "turnDeg", json!(120.0), 0).expect("same");
    assert!(!same.can_undo());
}

#[test]
fn closing_and_rotation_are_edits() {
    let mut editor = Editor::default();
    editor.set_closed(true, 0).expect("close");
    assert!(editor.document().track().closed);
    // The default layout's ends are far apart, so it stays open in the layout.
    assert!(!editor.layout().closed);
    let pivot = editor.rotation_pivot();
    editor.rotate_to(0.5, 10).expect("rotate");
    editor.rotate_to(1.0, 20).expect("rotate");
    // The pivot is the layout's centre, so it stays put while turning.
    let after = editor.rotation_pivot();
    assert!((pivot.0 - after.0).abs() < 0.05 && (pivot.1 - after.1).abs() < 0.05);
    assert!(editor.undo());
    assert_eq!(editor.document().track().rotation_rad, None);
}

#[test]
fn opening_a_preset_replaces_the_document_and_can_be_undone() {
    let mut editor = Editor::default();
    editor.select(Some(0)).expect("select");
    let preset = open_preset(0).expect("exists").expect("opens");
    let name = preset.meta().name.clone();
    editor.open(preset, 0).expect("open");
    assert_eq!(editor.document().meta().name, name);
    assert_eq!(editor.selected(), None);
    assert!(editor.undo());
    assert!(editor.document().meta().name.is_empty());
}

/// Largest distance any point of element `id` moved between two editors, metres.
fn moved_m(before: &Editor, after: &Editor, id: &str) -> f64 {
    let a = Anchor::of(before.document(), before.layout());
    let b = Anchor::of(after.document(), after.layout());
    let (p, q) = (
        a.points_of(id).expect("before"),
        b.points_of(id).expect("after"),
    );
    p.iter()
        .zip(q)
        .map(|(p, q)| (p.0 - q.0).hypot(p.1 - q.1))
        .fold(0.0, f64::max)
}

#[test]
fn editing_the_first_corner_leaves_the_rest_of_the_track_exactly_in_place() {
    let preset = open_preset(0).expect("exists").expect("opens");
    let mut editor = Editor::default();
    editor.open(preset, 0).expect("open");
    let before = editor.clone();
    let corner = (0..count(&editor))
        .find(|&i| kind_of(&editor.document().track().elements[i]) == ElementKind::Corner)
        .expect("has a corner");
    // One slider drag through several values.
    for (k, deg) in [150.0, 120.0, 60.0].into_iter().enumerate() {
        editor
            .set_field(corner, "turnDeg", json!(deg), 5000 + k as u64 * 100)
            .expect("set");
    }
    // Everything after the corner is the longer untouched stretch, so it does not move or turn.
    let ids = before.document().ids().to_vec();
    for id in &ids[corner + 1..] {
        let moved = moved_m(&before, &editor, id);
        assert!(moved < 1e-6, "{id} moved {moved} m");
    }
    assert!(
        moved_m(&before, &editor, &ids[corner]) > 1.0,
        "the corner changed"
    );
}

#[test]
fn dragging_a_slider_back_returns_the_track_to_where_it_was() {
    let mut editor = Editor::default();
    let start = editor.document().track().start.unwrap_or_default();
    for (i, deg) in [90.0, 60.0, 30.0, 75.0, 120.0].into_iter().enumerate() {
        editor
            .set_field(1, "turnDeg", json!(deg), i as u64 * 100)
            .expect("set");
    }
    let back = editor.document().track().start.unwrap_or_default();
    assert!((back.x - start.x).hypot(back.y - start.y) < 1e-6);
    assert!((back.heading - start.heading).abs() < 1e-9);
}

#[test]
fn undo_and_opening_drop_the_gesture_anchor() {
    let mut editor = Editor::default();
    editor.set_field(1, "turnDeg", json!(60.0), 0).expect("set");
    assert!(editor.anchor.is_some());
    assert!(editor.undo());
    assert!(editor.anchor.is_none());
    let preset = open_preset(1).expect("exists").expect("opens");
    let start = preset.track().start;
    editor.open(preset, 10).expect("open");
    assert!(editor.anchor.is_none());
    // An opened file keeps its own placement.
    assert_eq!(editor.document().track().start, start);
}
