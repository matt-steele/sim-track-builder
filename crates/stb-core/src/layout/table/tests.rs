//! Unit tests for element tables.

use super::*;
use crate::layout::spec::{
    ApexType, ChicaneDirection, ChicaneSpec, CornerSpec, StraightSpec, TurnDirection,
};

#[test]
fn exit_widths_follow_corner_width_change() {
    let corner = |width_change| {
        ElementSpec::Corner(CornerSpec {
            width_m: 10.0,
            direction: TurnDirection::Left,
            tightness: 0.5,
            turn_deg: 90.0,
            radius_change: 0.0,
            width_change,
            apex_type: ApexType::Single,
        })
    };
    let straight = ElementSpec::Straight(StraightSpec {
        width_m: 30.0,
        length_m: None,
    });
    assert!((exit_width_m(&corner(1.0)) - 13.0).abs() < 1e-9);
    assert!((exit_width_m(&corner(-1.0)) - 7.0).abs() < 1e-9);
    assert_eq!(exit_width_m(&straight), MAX_WIDTH_M);
}

#[test]
fn widths_are_clamped() {
    assert_eq!(
        (clamp_width(1.0), clamp_width(50.0), clamp_width(9.0)),
        (MIN_WIDTH_M, MAX_WIDTH_M, 9.0)
    );
}

#[test]
fn a_straight_moves_along_its_heading() {
    let start = Pose {
        x: 1.0,
        y: 2.0,
        heading: std::f64::consts::FRAC_PI_2,
    };
    let t = build_table(
        &ElementSpec::Straight(StraightSpec {
            width_m: 8.0,
            length_m: Some(50.0),
        }),
        start,
    );
    let end = t.end();
    assert!((end.x - 1.0).abs() < 1e-9 && (end.y - 52.0).abs() < 1e-9);
    assert!(t.half_width.iter().all(|&w| (w - 4.0).abs() < 1e-12));
    assert_eq!(t.pose(0), start);
}

#[test]
fn corners_turn_exactly_and_change_width() {
    let c = ElementSpec::Corner(CornerSpec {
        width_m: 10.0,
        direction: TurnDirection::Right,
        tightness: 0.5,
        turn_deg: 90.0,
        radius_change: 0.5,
        width_change: 1.0,
        apex_type: ApexType::Single,
    });
    let t = build_table(&c, Pose::default());
    assert!((t.end().heading + std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    assert!(t.curvature.iter().all(|&k| k <= 0.0));
    assert!((t.half_width[t.steps] - 6.5).abs() < 1e-9);
}

#[test]
fn chicanes_end_on_their_start_heading_offset_sideways() {
    let c = ElementSpec::Chicane(ChicaneSpec {
        width_m: 10.0,
        length_m: None,
        direction: ChicaneDirection::LeftRight,
        restriction: 0.5,
    });
    let t = build_table(&c, Pose::default());
    assert!(t.end().heading.abs() < 1e-12);
    // Left first, then back: the exit is north of the entry line.
    assert!(t.end().y > 1.0);
}

#[test]
fn zero_turn_corners_stay_straight() {
    let c = ElementSpec::Corner(CornerSpec {
        width_m: 10.0,
        direction: TurnDirection::Left,
        tightness: 0.5,
        turn_deg: 0.0,
        radius_change: 0.0,
        width_change: 0.0,
        apex_type: ApexType::Single,
    });
    let t = build_table(&c, Pose::default());
    assert!(t.curvature.iter().all(|&k| k == 0.0) && t.end().heading == 0.0);
}
