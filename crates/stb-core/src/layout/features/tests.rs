//! Unit tests for corner features.

use super::*;
use crate::layout::spec::{ChicaneDirection, ChicaneSpec, CornerSpec, StraightSpec, TurnDirection};

/// A corner of `turn_deg` degrees, `apex` apexes, turning `direction`.
fn corner(turn_deg: f64, direction: TurnDirection, apex: ApexType) -> ElementSpec {
    ElementSpec::Corner(CornerSpec {
        width_m: 8.0,
        direction,
        tightness: 0.5,
        turn_deg,
        radius_change: 0.0,
        width_change: 0.0,
        apex_type: apex,
    })
}

#[test]
fn straights_and_near_straight_corners_have_no_corners() {
    let straight = ElementSpec::Straight(StraightSpec {
        width_m: 8.0,
        length_m: Some(50.0),
    });
    assert!(element_corners(&straight, 0, 0.0, 50.0).is_empty());
    let tiny = corner(0.5, TurnDirection::Left, ApexType::Single);
    assert!(element_corners(&tiny, 0, 0.0, 10.0).is_empty());
}

#[test]
fn a_single_apex_sits_mid_corner_and_a_double_apex_has_two() {
    // Step 1: a constant-radius left corner has its apex in the middle.
    let left = element_corners(
        &corner(90.0, TurnDirection::Left, ApexType::Single),
        2,
        100.0,
        40.0,
    );
    assert_eq!(left.len(), 1);
    let c = &left[0];
    assert_eq!(
        (c.element, c.start_s, c.end_s, c.side),
        (2, 100.0, 140.0, 1.0)
    );
    assert!((c.apex_s[0] - 120.0).abs() < 1e-9);
    // Step 2: a right double apex has two apexes, one in each half.
    let right = element_corners(
        &corner(120.0, TurnDirection::Right, ApexType::Multi),
        0,
        0.0,
        40.0,
    );
    assert_eq!(right[0].side, -1.0);
    assert_eq!(right[0].apex_s.len(), 2);
    assert!(right[0].apex_s[0] < 20.0 && right[0].apex_s[1] > 20.0);
}

#[test]
fn a_chicane_is_two_opposite_corners() {
    let chicane = ElementSpec::Chicane(ChicaneSpec {
        width_m: 8.0,
        direction: ChicaneDirection::RightLeft,
        restriction: 0.5,
        length_m: None,
    });
    let corners = element_corners(&chicane, 1, 10.0, 60.0);
    assert_eq!(corners.len(), 2);
    assert_eq!((corners[0].side, corners[1].side), (-1.0, 1.0));
    assert_eq!(corners[0].end_s, corners[1].start_s);
    assert!(corners[0].apex_s[0] < 40.0 && corners[1].apex_s[0] > 40.0);
}

#[test]
fn a_shape_with_no_curvature_centres_its_apex() {
    // A straight shape has no weight anywhere, so the centroid falls back to the middle.
    assert_eq!(curvature_centroid(&Shape::Straight, 0.2, 0.6), 0.4);
}
