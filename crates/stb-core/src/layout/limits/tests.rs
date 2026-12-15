//! Unit tests for length limits.

use super::*;
use crate::layout::spec::{
    ApexType, ChicaneDirection, ChicaneSpec, CornerSpec, StraightSpec, TurnDirection,
};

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
fn chicanes_have_a_minimum_and_respect_their_set_length() {
    let chicane = |length_m| {
        ElementSpec::Chicane(ChicaneSpec {
            width_m: 10.0,
            length_m,
            direction: ChicaneDirection::LeftRight,
            restriction: 1.0,
        })
    };
    let min = minimum_length_m(&chicane(None));
    assert!(min > 2.0);
    assert_eq!(effective_length_m(&chicane(Some(1.0))), min);
    assert_eq!(effective_length_m(&chicane(Some(500.0))), 500.0);
}

#[test]
fn flat_shapes_have_a_unit_peak_ratio() {
    assert_eq!(peak_to_mean(&Shape::Straight), 1.0);
}
