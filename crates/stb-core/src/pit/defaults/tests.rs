use super::*;
use crate::editor::{ElementKind, new_element};

/// A corner turning `deg` degrees toward `direction`.
fn corner(direction: TurnDirection, deg: f64) -> ElementSpec {
    let mut element = new_element(ElementKind::Corner, 10.0);
    if let ElementSpec::Corner(c) = &mut element {
        c.direction = direction;
        c.turn_deg = deg;
    }
    element
}

/// A layout of the given elements.
fn track(elements: Vec<ElementSpec>) -> TrackSpec {
    TrackSpec {
        elements,
        ..TrackSpec::default()
    }
}

#[test]
fn inside_is_left_when_corners_turn_left_overall() {
    let t = track(vec![
        corner(TurnDirection::Left, 180.0),
        corner(TurnDirection::Right, 90.0),
        new_element(ElementKind::Straight, 10.0),
    ]);
    assert_eq!(inside_side(&t), Side::Left);
}

#[test]
fn inside_is_right_when_corners_turn_right_overall() {
    let t = track(vec![
        corner(TurnDirection::Right, 270.0),
        corner(TurnDirection::Left, 90.0),
        new_element(ElementKind::Straight, 10.0),
    ]);
    assert_eq!(inside_side(&t), Side::Right);
}

#[test]
fn inside_defaults_to_left_with_no_corners() {
    assert_eq!(inside_side(&TrackSpec::default()), Side::Left);
}

#[test]
fn beside_lays_one_straight_along_the_element() {
    let spec = PitLaneSpec::beside("e4", 500.0, Side::Left);
    assert_eq!(spec.elements.len(), 1);
    assert_eq!(spec.elements[0].id, FIRST_PIT_ELEMENT_ID);
    let ElementSpec::Straight(body) = &spec.elements[0].spec else {
        panic!("the body should be a straight");
    };
    assert_eq!(body.width_m, DEFAULT_PIT_WIDTH_M);
    assert!((body.length_m.unwrap() - 250.0).abs() < 1e-9);
    // Every place is on the same element and side, entry before body before exit.
    for point in [&spec.entry.at, &spec.anchor.at, &spec.exit.at] {
        assert_eq!(point.station.element, "e4");
        assert_eq!(point.side, Side::Left);
    }
    assert!(spec.entry.at.station.fraction < spec.anchor.at.station.fraction);
    assert!(spec.anchor.at.station.fraction < spec.exit.at.station.fraction);
    assert_eq!(spec.boxes.side, Side::Left);
    assert_eq!(spec.boxes.count, DEFAULT_PIT_BOXES);
    assert_eq!(spec.limiter.speed_kmh, DEFAULT_SPEED_KMH);
    assert!(!spec.crosses_track(crate::pit::PitEnd::Entry));
}

#[test]
fn a_new_pit_lane_passes_its_checks() {
    let spec = PitLaneSpec::beside("e1", 300.0, Side::Right);
    assert_eq!(spec.check(&["e1".to_owned()]), Ok(()));
}
