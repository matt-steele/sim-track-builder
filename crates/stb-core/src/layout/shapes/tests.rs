//! Unit tests for curvature and width shapes.

use super::*;
use crate::layout::spec::{ChicaneSpec, StraightSpec};

/// A corner with the given options.
fn corner(
    direction: TurnDirection,
    turn_deg: f64,
    radius_change: f64,
    apex: ApexType,
) -> ElementSpec {
    ElementSpec::Corner(CornerSpec {
        width_m: 10.0,
        direction,
        tightness: 0.5,
        turn_deg,
        radius_change,
        width_change: 0.0,
        apex_type: apex,
    })
}

#[test]
fn clamp_change_limits_and_defaults() {
    assert_eq!(clamp_change(2.0), 1.0);
    assert_eq!(clamp_change(-3.0), -1.0);
    assert_eq!(clamp_change(f64::NAN), 0.0);
    assert_eq!(clamp_change(0.4), 0.4);
}

#[test]
fn corner_shapes_turn_and_weight() {
    // Right turns are negative; turns clamp to 0..270 and NaN counts as 0.
    let Shape::Corner { total_turn, .. } =
        Shape::of(&corner(TurnDirection::Right, 90.0, 0.0, ApexType::Single))
    else {
        panic!("corner expected");
    };
    assert!((total_turn + std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    let big = Shape::of(&corner(TurnDirection::Left, 400.0, 0.0, ApexType::Single));
    assert!(
        matches!(big, Shape::Corner { total_turn, .. } if (total_turn - MAX_TURN_DEG.to_radians()).abs() < 1e-12)
    );
    let nan = Shape::of(&corner(
        TurnDirection::Left,
        f64::NAN,
        0.0,
        ApexType::Single,
    ));
    assert!(matches!(nan, Shape::Corner { total_turn, .. } if total_turn == 0.0));
    // Tightening grows curvature toward the exit; a double apex dips mid-corner.
    let tightening = Shape::of(&corner(TurnDirection::Left, 90.0, -1.0, ApexType::Single));
    assert!(tightening.weight(1.0) > tightening.weight(0.0));
    let multi = Shape::of(&corner(TurnDirection::Left, 90.0, 0.0, ApexType::Multi));
    assert!(multi.weight(0.25) > multi.weight(0.5));
}

#[test]
fn straight_and_chicane_shapes() {
    let straight = Shape::of(&ElementSpec::Straight(StraightSpec {
        width_m: 8.0,
        length_m: None,
    }));
    assert_eq!(straight.weight(0.5), 0.0);
    let make = |direction| {
        Shape::of(&ElementSpec::Chicane(ChicaneSpec {
            width_m: 8.0,
            length_m: None,
            direction,
            restriction: 1.0,
        }))
    };
    let lr = make(ChicaneDirection::LeftRight);
    let rl = make(ChicaneDirection::RightLeft);
    assert_eq!(
        (lr.weight(0.01), lr.weight(0.99), lr.weight(0.5)),
        (1.0, -1.0, 0.0)
    );
    assert_eq!(rl.weight(0.01), -1.0);
}

#[test]
fn ramps_and_width_profiles() {
    assert_eq!(
        (smootherstep(-1.0), smootherstep(0.5), smootherstep(2.0)),
        (0.0, 0.5, 1.0)
    );
    assert!((width_multiplier(1.0, 1.0) - 1.3).abs() < 1e-12);
    assert!((width_multiplier(-1.0, 1.0) - 0.7).abs() < 1e-12);
    assert_eq!(width_multiplier(1.0, 0.0), 1.0);
}
