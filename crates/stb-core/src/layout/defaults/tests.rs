//! Unit tests for default sizes.

use super::*;
use crate::layout::spec::{ApexType, ChicaneDirection, StraightSpec, TurnDirection};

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
fn chicane_rules_blend_and_share_the_length() {
    let open = chicane_rule(0.0);
    assert_eq!(open.turn_deg, 25.0);
    let tight = chicane_rule(1.0);
    assert!((tight.link_widths - 0.63).abs() < 1e-12);
    assert_eq!(chicane_rule(f64::NAN), chicane_rule(DEFAULT_RESTRICTION));
    // With no link the two lobes take half the length each.
    let (turn, fraction) = chicane_layout(0.0);
    assert!((turn - 25f64.to_radians()).abs() < 1e-12 && (fraction - 0.5).abs() < 1e-12);
    assert!(chicane_layout(1.0).1 < 0.5);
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
    let chicane = ElementSpec::Chicane(ChicaneSpec {
        width_m: 10.0,
        length_m: None,
        direction: ChicaneDirection::LeftRight,
        restriction: 0.0,
    });
    assert!((default_length_m(&chicane) - 2.0 * 4.5 * 25f64.to_radians() * 10.0).abs() < 1e-9);
    // A zero-degree corner keeps the floor length.
    let flat = ElementSpec::Corner(CornerSpec {
        turn_deg: 0.0,
        ..corner(0.5)
    });
    assert_eq!(default_length_m(&flat), MIN_ELEMENT_LENGTH_M);
}

#[test]
fn the_radius_range_runs_from_hairpin_to_fast() {
    assert_eq!(corner_radius_range(10.0), (6.0, 60.0));
    // It is the radius at the slider's two ends.
    let (hairpin, fast) = corner_radius_range(10.0);
    assert!((default_corner_radius(&corner(1.0)) - hairpin).abs() < 1e-9);
    assert!((default_corner_radius(&corner(0.0)) - fast).abs() < 1e-9);
}

#[test]
fn tightness_for_radius_inverts_the_radius() {
    for tightness in [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0] {
        let radius = default_corner_radius(&corner(tightness));
        assert!((tightness_for_radius(10.0, radius) - tightness).abs() < 1e-9);
    }
}

#[test]
fn tightness_for_radius_clamps_and_survives_bad_numbers() {
    assert_eq!(tightness_for_radius(10.0, 1.0), 1.0);
    assert_eq!(tightness_for_radius(10.0, 1000.0), 0.0);
    // Not a number counts as the medium radius.
    assert_eq!(tightness_for_radius(10.0, f64::NAN), 0.5);
}
