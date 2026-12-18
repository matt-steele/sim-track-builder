//! Unit tests for length limits.

use super::*;
use crate::layout::spec::{ApexType, CornerSpec, StraightSpec, TurnDirection};

/// A straight of the given set length.
fn straight(length_m: Option<f64>) -> ElementSpec {
    ElementSpec::Straight(StraightSpec {
        width_m: 10.0,
        length_m,
    })
}

/// A hairpin that widens.
fn hairpin() -> ElementSpec {
    ElementSpec::Corner(CornerSpec {
        width_m: 10.0,
        direction: TurnDirection::Left,
        tightness: 1.0,
        turn_deg: 180.0,
        radius_change: 0.0,
        width_change: 1.0,
        apex_type: ApexType::Multi,
    })
}

#[test]
fn straights_may_be_short_and_keep_their_length() {
    assert_eq!(minimum_length_m(&straight(None)), 1.0);
    assert_eq!(effective_length_m(&straight(Some(0.2))), 1.0);
    assert_eq!(effective_length_m(&straight(Some(123.0))), 123.0);
    assert_eq!(effective_length_m(&straight(Some(f64::NAN))), 60.0);
    // The slider's range is fixed, so its thumb says how long the straight is (U-03).
    assert_eq!(length_range_m(&straight(None)), (1.0, STRAIGHT_RANGE_MAX_M));
    let mut wide = straight(None);
    wide.set_width_m(20.0);
    assert_eq!(length_range_m(&wide), length_range_m(&straight(None)));
}

#[test]
fn corners_never_fold_and_ignore_set_lengths() {
    // A multi-apex hairpin's peak curvature forces a longer minimum than its mean.
    let h = hairpin();
    let min = minimum_length_m(&h);
    assert!(effective_length_m(&h) >= min);
    let (lo, hi) = length_range_m(&h);
    assert!(lo >= min && hi >= 20.0);
}

#[test]
fn a_corner_past_the_hairpin_keeps_a_one_foot_inside_edge() {
    // A flat 90 degree corner on 10 m track: saved hairpins keep the old 1.5 half width
    // limit, one past the hairpin only needs the inside edge to keep a foot.
    let mut c = CornerSpec {
        width_m: 10.0,
        direction: TurnDirection::Left,
        tightness: 1.0,
        turn_deg: 90.0,
        radius_change: 0.0,
        width_change: 0.0,
        apex_type: ApexType::Single,
    };
    let old = minimum_length_m(&ElementSpec::Corner(c.clone()));
    assert!((old - 7.5 * 90.0_f64.to_radians()).abs() < 1e-9);
    c.tightness = 1.02;
    let new = minimum_length_m(&ElementSpec::Corner(c.clone()));
    assert!((new - (5.0 + MIN_INSIDE_EDGE_RADIUS_M) * 90.0_f64.to_radians()).abs() < 1e-9);
}

#[test]
fn flat_shapes_have_a_unit_peak_ratio() {
    assert_eq!(peak_to_mean(&Shape::Straight), 1.0);
}
