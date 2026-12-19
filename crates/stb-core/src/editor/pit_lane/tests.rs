//! Unit tests for the pit lane in the document.

use serde_json::json;

use super::*;
use crate::editor::open_file;
use crate::pit::{PitError, Side};

/// The default document (straight, corner, straight) with a pit lane beside element 0.
fn with_pit() -> Document {
    let mut doc = Document::default();
    doc.add_pit_lane(0).unwrap();
    doc
}

/// The body element ids of a document's pit lane.
fn body_ids(doc: &Document) -> Vec<String> {
    doc.pit_lane()
        .unwrap()
        .elements
        .iter()
        .map(|e| e.id.clone())
        .collect()
}

#[test]
fn a_document_starts_with_no_pit_lane() {
    let mut doc = Document::default();
    assert!(doc.pit_lane().is_none());
    // Pit edits are refused until there is one.
    let error = doc.remove_pit_element(0).unwrap_err();
    assert!(error.to_string().contains("no pit lane"));
}

#[test]
fn adding_puts_one_lane_beside_the_element_on_the_inside() {
    let mut doc = with_pit();
    let pit = doc.pit_lane().unwrap();
    assert_eq!(pit.anchor.at.station.element, "e1");
    // The default corner turns right, so the inside is the right.
    assert_eq!(pit.anchor.at.side, Side::Right);
    assert!(
        doc.add_pit_lane(1)
            .unwrap_err()
            .to_string()
            .contains("already")
    );
    assert_eq!(
        Document::default().add_pit_lane(9),
        Err(EditError::NoSuchElement(9))
    );
    doc.remove_pit_lane();
    assert!(doc.pit_lane().is_none());
}

#[test]
fn body_elements_insert_with_fresh_ids_and_neighbour_width() {
    let mut doc = with_pit();
    doc.set_pit_field(0, "widthM", json!(9.0)).unwrap();
    assert_eq!(doc.insert_pit_element(ElementKind::Corner, 1).unwrap(), 1);
    assert_eq!(doc.insert_pit_element(ElementKind::Straight, 0).unwrap(), 0);
    assert_eq!(body_ids(&doc), ["p3", "p1", "p2"]);
    let pit = doc.pit_lane().unwrap();
    assert!(pit.elements.iter().all(|e| e.spec.width_m() == 9.0));
    assert_eq!(
        doc.insert_pit_element(ElementKind::Straight, 9),
        Err(EditError::NoSuchElement(9))
    );
}

#[test]
fn the_body_keeps_at_least_one_element() {
    let mut doc = with_pit();
    doc.insert_pit_element(ElementKind::Corner, 1).unwrap();
    doc.remove_pit_element(0).unwrap();
    assert_eq!(body_ids(&doc), ["p2"]);
    assert_eq!(
        doc.remove_pit_element(0),
        Err(EditError::Pit(PitError::NoBody))
    );
    assert_eq!(doc.remove_pit_element(5), Err(EditError::NoSuchElement(5)));
    // A refused edit changes nothing.
    assert_eq!(body_ids(&doc), ["p2"]);
}

#[test]
fn changing_kind_keeps_id_and_width() {
    let mut doc = with_pit();
    doc.change_pit_kind(0, ElementKind::Corner).unwrap();
    let pit = doc.pit_lane().unwrap();
    assert_eq!(kind_of(&pit.elements[0].spec), ElementKind::Corner);
    assert_eq!(pit.elements[0].id, "p1");
    assert_eq!(
        pit.elements[0].spec.width_m(),
        crate::pit::DEFAULT_PIT_WIDTH_M
    );
    // The same kind again changes nothing; a missing element is refused.
    doc.change_pit_kind(0, ElementKind::Corner).unwrap();
    assert_eq!(
        doc.change_pit_kind(3, ElementKind::Straight),
        Err(EditError::NoSuchElement(3))
    );
}

#[test]
fn body_fields_are_set_by_save_name_and_checked() {
    let mut doc = with_pit();
    doc.set_pit_field(0, "lengthM", json!(150.0)).unwrap();
    assert!(doc.set_pit_field(0, "turnDeg", json!(10)).is_err());
    assert!(matches!(
        doc.set_pit_field(0, "widthM", json!(40.0)),
        Err(EditError::Pit(PitError::OutOfRange { .. }))
    ));
    assert_eq!(
        doc.set_pit_field(4, "widthM", json!(9.0)),
        Err(EditError::NoSuchElement(4))
    );
}

#[test]
fn removing_a_main_element_moves_pit_places_to_a_neighbour() {
    let mut doc = with_pit();
    doc.append(ElementKind::Straight).unwrap();
    // Everything sits on e1; removing it moves the places to the start of e2.
    doc.remove(0).unwrap();
    let pit = doc.pit_lane().unwrap();
    for point in [&pit.anchor.at, &pit.entry.at, &pit.exit.at] {
        assert_eq!(
            (point.station.element.as_str(), point.station.fraction),
            ("e2", 0.0)
        );
    }
    assert_eq!(pit.check(doc.ids()), Ok(()));
    // Places on a later element go to the end of the one before.
    doc.set_pit_place(crate::editor::PitPlace::Body, 2, 0.5, Side::Left)
        .unwrap();
    doc.remove(2).unwrap();
    let at = &doc.pit_lane().unwrap().anchor.at;
    assert_eq!(
        (at.station.element.as_str(), at.station.fraction),
        ("e3", 1.0)
    );
    // With no pit lane, removing still works.
    let mut plain = Document::default();
    plain.remove(0).unwrap();
}

#[test]
fn the_pit_lane_saves_and_reopens() {
    let mut doc = with_pit();
    doc.insert_pit_element(ElementKind::Corner, 1).unwrap();
    let text = doc.to_file_text("Pits", "NOW");
    let again = open_file(&text).unwrap();
    assert_eq!(again.pit_lane(), doc.pit_lane());
    assert!(!again.meta().scenario_extras.contains_key(PIT_LANE_FIELD));
    // No pit lane, no field.
    let plain = Document::default().to_file_text("Plain", "NOW");
    assert!(!plain.contains(PIT_LANE_FIELD));
}

#[test]
fn a_pit_lane_that_does_not_fit_the_track_is_kept_as_read() {
    let mut doc = with_pit();
    doc.pit.as_mut().unwrap().exit.at.station.element = "e99".to_owned();
    let text = doc.to_file_text("Odd", "NOW");
    let again = open_file(&text).unwrap();
    assert!(again.pit_lane().is_none());
    // It stays an extra, so saving writes it back unchanged.
    let kept = &again.meta().scenario_extras[PIT_LANE_FIELD];
    assert_eq!(kept["exit"]["at"]["element"], json!("e99"));
    // A field that does not even read as a pit lane is kept too.
    let mut extras = Map::new();
    extras.insert(PIT_LANE_FIELD.to_owned(), json!("junk"));
    assert!(take_pit_lane(&mut extras, &[]).is_none());
    assert_eq!(extras[PIT_LANE_FIELD], json!("junk"));
}

#[test]
fn next_pit_id_skips_used_numbers() {
    let mut spec = PitLaneSpec::beside("e1", 100.0, Side::Left);
    spec.elements[0].id = "p7".to_owned();
    assert_eq!(next_pit_id(&spec), "p8");
    spec.elements[0].id = "odd".to_owned();
    assert_eq!(next_pit_id(&spec), "p1");
}

#[test]
fn an_old_save_with_tight_spacing_and_no_box_size_keeps_its_pit_lane() {
    // Saved before box size was checked: spacing 5 m, box length and width 0 (no outline).
    let mut doc = with_pit();
    let spec = doc.pit.as_mut().unwrap();
    spec.boxes.spacing_m = 5.0;
    spec.markings.box_length_m = 0.0;
    spec.markings.box_width_m = 0.0;
    let text = doc.to_file_text("Old", "NOW");
    let again = open_file(&text).unwrap();
    let loaded = again.pit_lane().expect("the pit lane loads");
    // Boxes stay where they were; the box is fitted to the spacing.
    assert_eq!(loaded.boxes.spacing_m, 5.0);
    assert_eq!(loaded.markings.box_length_m, 4.0);
    assert!(loaded.markings.box_width_m > 0.0);
    assert!(!again.meta().scenario_extras.contains_key(PIT_LANE_FIELD));
}
