//! Unit tests for default sizes.

use super::*;
use crate::layout::spec::{ApexType, StraightSpec, TurnDirection};

/// A 90° corner of the given tightness on 10 m track.
fn corner(tightness: f64) -> CornerSpec {
    CornerSpec {
        width_m: 10.0,
        direction: TurnDirection::Left,
        tightness,
        turn_deg: 90.0,
        radius_change: 0.0,
        width_change: 0.0,
        apex_type: ApexType::Single,
    }
}

#[test]
fn corner_radius_follows_the_anchors() {
    // Fast 5w+10, medium 2.5w+5, hairpin 0.5w+1; not-a-number counts as medium.
    assert!((default_corner_radius(&corner(0.0)) - 60.0).abs() < 1e-9);
    assert!((default_corner_radius(&corner(0.5)) - 30.0).abs() < 1e-9);
    assert!((default_corner_radius(&corner(1.0)) - 6.0).abs() < 1e-9);
    assert!((default_corner_radius(&corner(f64::NAN)) - 30.0).abs() < 1e-9);
    assert!((default_corner_radius(&corner(0.25)) - 45.0).abs() < 1e-9);
}

#[test]
fn default_lengths_by_kind() {
    let straight = ElementSpec::Straight(StraightSpec {
        width_m: 10.0,
        length_m: None,
    });
    assert!((default_length_m(&straight) - 60.0).abs() < 1e-9);
    let c = ElementSpec::Corner(corner(0.5));
    assert!((default_length_m(&c) - 30.0 * std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    // A zero-degree corner keeps the floor length.
    let flat = ElementSpec::Corner(CornerSpec {
        turn_deg: 0.0,
        ..corner(0.5)
    });
    assert_eq!(default_length_m(&flat), MIN_ELEMENT_LENGTH_M);
}

#[test]
fn the_radius_range_runs_from_one_foot_inside_edge_to_fast() {
    let (tightest, fast) = corner_radius_range(10.0);
    // The tightest corner's inside edge is one foot: half the width plus 0.3048 m.
    assert!((tightest - (5.0 + MIN_INSIDE_EDGE_RADIUS_M)).abs() < 1e-9);
    assert_eq!(fast, 60.0);
    // The hairpin (tightness 1) is unchanged and sits inside the range.
    assert_eq!(default_corner_radius(&corner(1.0)), 6.0);
    // Past the hairpin the radius keeps falling to the tightest, and stops there.
    let past = tightness_for_radius(10.0, tightest);
    assert!(past > 1.0);
    assert!((default_corner_radius(&corner(past)) - tightest).abs() < 1e-9);
    assert!((default_corner_radius(&corner(past + 5.0)) - tightest).abs() < 1e-9);
    assert!((default_corner_radius(&corner(0.0)) - fast).abs() < 1e-9);
}

#[test]
fn tightness_for_radius_inverts_the_radius() {
    for tightness in [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0, 1.01] {
        let radius = default_corner_radius(&corner(tightness));
        assert!((tightness_for_radius(10.0, radius) - tightness).abs() < 1e-9);
    }
}

#[test]
fn tightness_for_radius_clamps_and_survives_bad_numbers() {
    // Tighter than a one foot inside edge is held there.
    assert_eq!(
        tightness_for_radius(10.0, 1.0),
        tightness_for_radius(10.0, corner_radius_range(10.0).0)
    );
    // Past the fast end is below 0, and nothing is wider than the cap.
    assert!(tightness_for_radius(10.0, 1000.0) < 0.0);
    assert_eq!(
        tightness_for_radius(10.0, 1e9),
        tightness_for_radius(10.0, MAX_CORNER_RADIUS_M)
    );
    // Not a number counts as the medium radius.
    assert_eq!(tightness_for_radius(10.0, f64::NAN), 0.5);
}

#[test]
fn a_radius_past_the_fast_end_is_kept_in_metres() {
    // 10 m track: fast is 60 m. 150 m and 900 m round-trip through tightness (T-147).
    for radius in [150.0, 900.0, MAX_CORNER_RADIUS_M] {
        let tightness = tightness_for_radius(10.0, radius);
        assert!(tightness < 0.0);
        assert!((default_corner_radius(&corner(tightness)) - radius).abs() < 1e-6);
    }
    // A saved tightness far below 0 still stops at the cap.
    assert_eq!(default_corner_radius(&corner(-1e6)), MAX_CORNER_RADIUS_M);
}

#[test]
fn radius_at_is_factor_times_width_plus_offset() {
    assert_eq!(radius_at((2.0, 3.0), 10.0), 23.0);
}
