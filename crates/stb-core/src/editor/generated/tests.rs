//! Unit tests for remembering auto-closed elements.

use crate::editor::{Editor, open_preset};
use crate::layout::ElementSpec;

/// An editor holding preset 0, auto-closed.
fn closed_preset() -> Editor {
    let mut editor = Editor::default();
    editor.open(open_preset(0).unwrap().unwrap(), 0).unwrap();
    editor.auto_close(1_000).unwrap();
    editor
}

#[test]
fn a_fresh_document_has_nothing_generated() {
    assert!(Editor::default().document().generated_elements().is_empty());
}

#[test]
fn auto_close_marks_exactly_its_new_elements() {
    let editor = closed_preset();
    let made = editor.document().generated_elements();
    assert!(!made.is_empty());
    let all = &editor.document().track().elements;
    let count = made.len();
    assert_eq!(
        made.into_iter().cloned().collect::<Vec<ElementSpec>>(),
        all[all.len() - count..]
    );
}

#[test]
fn an_edited_element_stops_counting_as_generated() {
    let mut editor = closed_preset();
    assert!(!editor.document().generated_elements().is_empty());
    // Changing every width edits every element, the generated ones included.
    let width = editor.document().track().elements[0].width_m();
    editor.set_all_widths(width + 1.0, 2_000).unwrap();
    assert!(editor.document().generated_elements().is_empty());
}

#[test]
fn removing_the_tail_stops_at_the_minimum_and_clears_the_memory() {
    let mut editor = closed_preset();
    let mut doc = editor.document().clone();
    let removed = doc.remove_generated_tail().unwrap();
    assert!(removed > 0);
    assert!(doc.generated_elements().is_empty());
    assert!(doc.track().elements.len() >= crate::editor::MIN_ELEMENTS);
    // Nothing left to remove the second time.
    assert_eq!(doc.remove_generated_tail().unwrap(), 0);
    let _ = &mut editor;
}
