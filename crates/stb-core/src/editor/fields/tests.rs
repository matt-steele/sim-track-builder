//! Unit tests for the field descriptions.

use super::*;
use crate::editor::document::Document;
use crate::editor::element::{ElementKind, new_element};

/// The field names of a new element of `kind`.
fn names(kind: ElementKind) -> Vec<&'static str> {
    fields_of(&new_element(kind, 8.0))
        .iter()
        .map(|f| f.name)
        .collect()
}

#[test]
fn each_kind_lists_its_fields_in_editor_order() {
    assert_eq!(names(ElementKind::Straight), ["widthM", "lengthM"]);
    assert_eq!(
        names(ElementKind::Corner),
        [
            "direction",
            "apexType",
            "turnDeg",
            "tightness",
            "radiusChange",
            "widthM",
            "widthChange"
        ]
    );
    assert_eq!(
        names(ElementKind::Chicane),
        ["direction", "restriction", "widthM", "lengthM"]
    );
}

#[test]
fn values_match_the_element() {
    let corner = fields_of(&new_element(ElementKind::Corner, 9.0));
    assert_eq!(corner[0].value, "right");
    assert_eq!(corner[2].value, 120.0);
    assert_eq!(corner[5].value, 9.0);
    // An unset length reads as the length the element is built at.
    let straight = new_element(ElementKind::Straight, 8.0);
    assert_eq!(fields_of(&straight)[1].value, effective_length_m(&straight));
}

#[test]
fn every_field_and_choice_can_be_set_back() {
    // Each field's own value, and each choice option, is accepted by set_field.
    for kind in ElementKind::ALL {
        let mut doc = Document::default();
        doc.change_kind(0, kind).expect("kind");
        for field in fields_of(doc.element(0).expect("there")) {
            doc.set_field(0, field.name, field.value.clone())
                .expect(field.name);
            if let Control::Choice(options) = field.control {
                for (value, _) in options {
                    doc.set_field(0, field.name, Value::from(*value))
                        .expect(value);
                }
            }
        }
    }
}

#[test]
fn length_ranges_follow_the_element() {
    let straight = new_element(ElementKind::Straight, 8.0);
    let Control::Slider { min, max, .. } = fields_of(&straight)[1].control else {
        panic!("length is a slider");
    };
    assert_eq!((min, max), length_range_m(&straight));
}

#[test]
fn auto_length_is_reported() {
    assert!(length_is_auto(&new_element(ElementKind::Straight, 8.0)));
    assert!(length_is_auto(&new_element(ElementKind::Chicane, 8.0)));
    assert!(length_is_auto(&new_element(ElementKind::Corner, 8.0)));
    let mut doc = Document::default();
    doc.set_field(0, LENGTH_FIELD, Value::from(30.0))
        .expect("set");
    assert!(!length_is_auto(doc.element(0).expect("there")));
    doc.change_kind(0, ElementKind::Chicane).expect("kind");
    doc.set_field(0, LENGTH_FIELD, Value::from(30.0))
        .expect("set");
    assert!(!length_is_auto(doc.element(0).expect("there")));
}

#[test]
fn spectrum_sliders_run_to_one_with_no_unit() {
    let Control::Slider {
        min,
        max,
        unit,
        ends,
        ..
    } = spectrum(-1.0, ("a", "b"))
    else {
        panic!("a slider");
    };
    assert_eq!((min, max, unit, ends), (-1.0, 1.0, "", ("a", "b")));
}
