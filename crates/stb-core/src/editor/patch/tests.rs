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
    assert!(c.tightness < 0.0, "past the fast end is below the slider");
    assert!(
        (default_corner_radius(c) - 500.0).abs() < 1e-9,
        "kept in metres (T-147)"
    );
}

#[test]
fn a_radius_must_be_a_number_and_belongs_to_corners() {
    let mut doc = Document::default();
    assert!(doc.set_field(1, "radiusM", json!("wide")).is_err());
    assert!(doc.set_field(0, "radiusM", json!(30.0)).is_err());
}

#[test]
fn widening_keeps_a_corners_radius_in_metres() {
    let mut e = new_element(ElementKind::Corner, 8.0);
    // A mid-range radius that both widths can reach.
    let ElementSpec::Corner(c) = &mut e else {
        panic!("not a corner");
    };
    c.tightness = 0.5;
    let before = default_corner_radius(c);
    set_width_keeping_radius(&mut e, 13.0);
    let ElementSpec::Corner(c) = &e else {
        panic!("not a corner");
    };
    assert_eq!(c.width_m, 13.0);
    assert!((default_corner_radius(c) - before).abs() < 1e-9);
}

#[test]
fn widening_a_straight_changes_only_its_width() {
    let mut e = new_element(ElementKind::Straight, 8.0);
    set_width_keeping_radius(&mut e, 13.0);
    assert_eq!(e.width_m(), 13.0);
}

#[test]
fn widening_pins_a_straights_default_length() {
    let mut e = new_element(ElementKind::Straight, 8.0);
    let ElementSpec::Straight(s) = &mut e else {
        panic!("not a straight");
    };
    s.length_m = None;
    let before = default_length_m(&e);
    set_width_keeping_radius(&mut e, 13.0);
    let ElementSpec::Straight(s) = &e else {
        panic!("not a straight");
    };
    assert_eq!(s.length_m, Some(before));
}

#[test]
fn widths_outside_the_range_are_clamped_and_bad_numbers_left() {
    let mut track = TrackSpec {
        elements: vec![new_element(ElementKind::Straight, 8.0); 3],
        ..TrackSpec::default()
    };
    set_width(&mut track.elements[0], 1e9);
    set_width(&mut track.elements[1], 0.5);
    set_width(&mut track.elements[2], f64::NAN);
    clamp_widths(&mut track);
    assert_eq!(track.elements[0].width_m(), crate::layout::MAX_WIDTH_M);
    assert_eq!(track.elements[1].width_m(), crate::layout::MIN_WIDTH_M);
    assert!(track.elements[2].width_m().is_nan());
}
