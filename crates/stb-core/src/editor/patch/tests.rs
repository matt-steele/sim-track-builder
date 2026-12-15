//! Unit tests for setting element fields.

use super::*;
use crate::editor::element::{ElementKind, new_element};
use crate::layout::TurnDirection;
use serde_json::json;

#[test]
fn width_is_set_on_every_kind() {
    for kind in ElementKind::ALL {
        let mut e = new_element(kind, 8.0);
        set_width(&mut e, 13.0);
        assert_eq!(e.width_m(), 13.0);
    }
}

#[test]
fn fields_are_set_by_their_save_names() {
    let mut doc = Document::default();
    doc.set_field(1, "direction", json!("left"))
        .expect("direction");
    doc.set_field(1, "turnDeg", json!(30)).expect("degrees");
    let ElementSpec::Corner(c) = doc.element(1).expect("there") else {
        panic!("not a corner");
    };
    assert_eq!(c.direction, TurnDirection::Left);
    assert_eq!(c.turn_deg, 30.0);
}

#[test]
fn optional_lengths_can_be_set_and_cleared() {
    let mut doc = Document::default();
    doc.set_field(0, "lengthM", json!(42.0)).expect("set");
    let ElementSpec::Straight(s) = doc.element(0).expect("there") else {
        panic!("not a straight");
    };
    assert_eq!(s.length_m, Some(42.0));
    doc.set_field(0, "lengthM", Value::Null).expect("clear");
    let ElementSpec::Straight(s) = doc.element(0).expect("there") else {
        panic!("not a straight");
    };
    assert_eq!(s.length_m, None);
}

#[test]
fn bad_fields_change_nothing() {
    let mut doc = Document::default();
    let before = doc.clone();
    for (index, name, value) in [
        (1, "kind", json!("straight")),
        (1, "lengthM", json!(10)),
        (1, "wings", json!(1)),
        (1, "turnDeg", json!("lots")),
        (1, "direction", json!("up")),
        (1, "widthM", Value::Null),
    ] {
        assert!(
            matches!(
                doc.set_field(index, name, value),
                Err(EditError::BadField(_))
            ),
            "{name}"
        );
    }
    assert_eq!(
        doc.set_field(5, "widthM", json!(9)),
        Err(EditError::NoSuchElement(5))
    );
    assert_eq!(doc, before);
}

#[test]
fn a_corner_radius_in_metres_sets_its_tightness() {
    let mut doc = Document::default();
    // A new corner on 8 m track: 5 m is the hairpin end and 50 m the fast end.
    doc.set_field(1, "radiusM", json!(5.0)).expect("hairpin");
    let ElementSpec::Corner(c) = doc.element(1).expect("there") else {
        panic!("not a corner");
    };
    assert_eq!(c.tightness, 1.0);
    doc.set_field(1, "radiusM", json!(500.0))
        .expect("past fast");
    let ElementSpec::Corner(c) = doc.element(1).expect("there") else {
        panic!("not a corner");
    };
    assert_eq!(c.tightness, 0.0, "past the fast end clamps to it");
}

#[test]
fn a_radius_must_be_a_number_and_belongs_to_corners() {
    let mut doc = Document::default();
    assert!(doc.set_field(1, "radiusM", json!("wide")).is_err());
    assert!(doc.set_field(0, "radiusM", json!(30.0)).is_err());
}
