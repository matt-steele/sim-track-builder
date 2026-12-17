//! Unit tests for document edits.

use super::*;
use crate::layout::LayoutError;
use crate::layout::{CornerSpec, build_layout};

/// The kinds of a document's elements, in order.
fn kinds(doc: &Document) -> Vec<ElementKind> {
    doc.track().elements.iter().map(kind_of).collect()
}

/// The last sample's pose of a document's layout.
fn end_pose(doc: &Document) -> Pose {
    let layout = build_layout(doc.track()).expect("builds");
    layout.samples[layout.samples.len() - 1].pose
}

#[test]
fn the_default_document_is_straight_corner_straight() {
    let doc = Document::default();
    assert_eq!(
        kinds(&doc),
        [
            ElementKind::Straight,
            ElementKind::Corner,
            ElementKind::Straight
        ]
    );
    assert_eq!(doc.ids(), ["e1", "e2", "e3"]);
    assert_eq!(doc.meta(), &FileMeta::default());
    assert!(doc.element(3).is_err());
}

#[test]
fn ids_from_a_file_are_kept_only_when_unique() {
    let track = Document::default().track().clone();
    let ids = vec!["e7".to_owned(), "x".to_owned(), "e2".to_owned()];
    let doc = Document::from_track(track.clone(), ids.clone(), FileMeta::default());
    assert_eq!(doc.ids(), ids.as_slice());
    assert_eq!(doc.next_id, 8);
    let dup = vec!["a".to_owned(), "a".to_owned(), "b".to_owned()];
    assert_eq!(
        Document::from_track(track.clone(), dup, FileMeta::default()).ids(),
        ["e1", "e2", "e3"]
    );
    let empty = vec![String::new(), "a".to_owned(), "b".to_owned()];
    assert_eq!(
        Document::from_track(track, empty, FileMeta::default()).ids()[0],
        "e1"
    );
}

#[test]
fn append_starts_at_the_exit_width_with_a_fresh_id() {
    let mut doc = Document::default();
    doc.set_field(2, "widthM", 12.0.into()).expect("set");
    assert_eq!(doc.append(ElementKind::Corner), Ok(3));
    assert_eq!(doc.element(3).expect("added").width_m(), 12.0);
    assert_eq!(doc.ids()[3], "e4");
}

#[test]
fn prepend_moves_the_start_so_the_rest_stays_put() {
    let mut doc = Document::default();
    let before = end_pose(&doc);
    assert_eq!(doc.prepend(ElementKind::Corner), Ok(0));
    assert_eq!(kinds(&doc)[0], ElementKind::Corner);
    let after = end_pose(&doc);
    assert!((before.x - after.x).abs() < 1e-3 && (before.y - after.y).abs() < 1e-3);
}

#[test]
fn insert_only_at_seams() {
    let mut doc = Document::default();
    assert_eq!(
        doc.insert(ElementKind::Corner, 0),
        Err(EditError::NoSuchElement(0))
    );
    assert_eq!(
        doc.insert(ElementKind::Corner, 3),
        Err(EditError::NoSuchElement(3))
    );
    assert_eq!(doc.insert(ElementKind::Corner, 1), Ok(1));
    assert_eq!(kinds(&doc)[1], ElementKind::Corner);
}

#[test]
fn remove_keeps_the_minimum() {
    let mut doc = Document::default();
    assert_eq!(doc.remove(9), Err(EditError::NoSuchElement(9)));
    assert_eq!(doc.remove(1), Ok(()));
    assert_eq!(doc.ids(), ["e1", "e3"]);
    assert_eq!(doc.remove(0), Err(EditError::TooFewElements));
}

#[test]
fn adding_stops_at_the_element_limit() {
    let mut doc = Document::default();
    while doc.track().elements.len() < MAX_ELEMENTS {
        doc.append(ElementKind::Straight).expect("room");
    }
    assert_eq!(
        doc.append(ElementKind::Straight),
        Err(EditError::TooManyElements)
    );
    assert_eq!(
        doc.prepend(ElementKind::Straight),
        Err(EditError::TooManyElements)
    );
    assert_eq!(
        doc.insert(ElementKind::Straight, 1),
        Err(EditError::TooManyElements)
    );
}

#[test]
fn changing_kind_remembers_the_old_settings() {
    let mut doc = Document::default();
    doc.set_field(1, "turnDeg", 45.0.into()).expect("set");
    doc.change_kind(1, ElementKind::Straight)
        .expect("to straight");
    assert_eq!(kinds(&doc)[1], ElementKind::Straight);
    doc.set_field(1, "widthM", 10.0.into()).expect("set");
    doc.change_kind(1, ElementKind::Corner).expect("back");
    // The corner's turn comes back, at the straight's newer width.
    let ElementSpec::Corner(CornerSpec {
        turn_deg, width_m, ..
    }) = doc.element(1).expect("there")
    else {
        panic!("not a corner");
    };
    assert_eq!((*turn_deg, *width_m), (45.0, 10.0));
    // Same kind is a no-op; a missing element is an error.
    let before = doc.clone();
    doc.change_kind(1, ElementKind::Corner).expect("same");
    assert_eq!(doc, before);
    assert!(doc.change_kind(7, ElementKind::Corner).is_err());
}

#[test]
fn removing_forgets_kind_memory() {
    let mut doc = Document::default();
    doc.change_kind(1, ElementKind::Straight).expect("change");
    assert!(doc.kind_memory.contains_key("e2"));
    doc.remove(1).expect("remove");
    assert!(doc.kind_memory.is_empty());
}

#[test]
fn widths_loop_and_rotation_apply_to_the_whole_layout() {
    let mut doc = Document::default();
    doc.set_all_widths(14.0);
    assert!(doc.track().elements.iter().all(|e| e.width_m() == 14.0));
    doc.set_closed(true);
    assert!(doc.track().closed);
    doc.rotate_to(1.0, (0.0, 0.0));
    assert_eq!(doc.track().rotation_rad, Some(1.0));
    // Rotating about the origin from an origin start leaves the start where it was.
    let start = doc.track().start.expect("set");
    assert!(start.x.abs() < 1e-12 && start.y.abs() < 1e-12);
}

#[test]
fn errors_describe_themselves() {
    for e in [
        EditError::NoSuchElement(0),
        EditError::TooFewElements,
        EditError::TooManyElements,
        EditError::BadField("nope".to_owned()),
        EditError::Layout(LayoutError::BadElementCount(0)),
    ] {
        assert!(!e.to_string().is_empty());
    }
    // The largest index (a negative index from the UI) does not overflow.
    assert!(
        EditError::NoSuchElement(usize::MAX)
            .to_string()
            .contains("no element")
    );
}

#[test]
fn all_widths_keeps_the_layout_where_it_is() {
    let mut doc = Document::default();
    let before = end_pose(&doc);
    doc.set_all_widths(13.0);
    let after = end_pose(&doc);
    // Radii are unchanged in metres, so the far end does not move.
    assert!((before.x - after.x).abs() < 1e-6 && (before.y - after.y).abs() < 1e-6);
}

#[test]
fn usable_ids_keeps_unique_non_empty_ids_and_otherwise_numbers_afresh() {
    let own = vec!["a".to_owned(), "b".to_owned()];
    assert_eq!(usable_ids(own.clone(), 2), own);
    let fresh = vec![format!("{ID_PREFIX}1"), format!("{ID_PREFIX}2")];
    assert_eq!(usable_ids(vec!["a".to_owned(), "a".to_owned()], 2), fresh);
    assert_eq!(usable_ids(vec!["a".to_owned(), String::new()], 2), fresh);
    assert_eq!(usable_ids(own, 3).len(), 3);
}
