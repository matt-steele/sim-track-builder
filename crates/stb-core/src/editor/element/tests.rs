//! Unit tests for the element factory.

use super::*;

#[test]
fn kinds_round_trip_through_their_names() {
    for kind in ElementKind::ALL {
        assert_eq!(ElementKind::from_name(kind.name()), Some(kind));
        assert_eq!(kind.to_string(), kind.name());
    }
    assert_eq!(ElementKind::from_name("hairpin"), None);
}

#[test]
fn new_elements_have_the_kind_and_width_asked_for() {
    for kind in ElementKind::ALL {
        let element = new_element(kind, 11.0);
        assert_eq!(kind_of(&element), kind);
        assert_eq!(element.width_m(), 11.0);
    }
}

#[test]
fn new_corners_and_chicanes_use_the_web_defaults() {
    let ElementSpec::Corner(c) = new_element(ElementKind::Corner, 8.0) else {
        panic!("not a corner");
    };
    assert_eq!(c.turn_deg, 120.0);
    assert_eq!(c.direction, TurnDirection::Right);
    assert_eq!(c.tightness, DEFAULT_TIGHTNESS);
    let ElementSpec::Chicane(ch) = new_element(ElementKind::Chicane, 8.0) else {
        panic!("not a chicane");
    };
    assert_eq!(ch.direction, ChicaneDirection::LeftRight);
    assert!(ch.length_m.is_none());
}
