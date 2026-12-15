//! Unit tests for placing layouts.

use super::*;
use crate::layout::build::build_layout;
use crate::layout::spec::{
    ApexType, ChicaneDirection, ChicaneSpec, CornerSpec, StraightSpec, TrackSpec, TurnDirection,
};
use std::f64::consts::FRAC_PI_2;

/// Tolerance for positions, metres.
const EPS: f64 = 1e-6;

/// A 90° corner with a width change.
fn corner(width_change: f64) -> ElementSpec {
    ElementSpec::Corner(CornerSpec {
        width_m: 10.0,
        direction: TurnDirection::Left,
        tightness: 0.5,
        turn_deg: 90.0,
        radius_change: 0.0,
        width_change,
        apex_type: ApexType::Single,
    })
}

/// A straight of `length_m`.
fn straight(length_m: f64) -> ElementSpec {
    ElementSpec::Straight(StraightSpec {
        width_m: 10.0,
        length_m: Some(length_m),
    })
}

#[test]
fn rotating_a_quarter_turn_swaps_axes() {
    let p = rotate_pose(
        Pose {
            x: 1.0,
            y: 0.0,
            heading: 0.0,
        },
        FRAC_PI_2,
    );
    assert!(p.x.abs() < EPS && (p.y - 1.0).abs() < EPS);
    assert!((p.heading - FRAC_PI_2).abs() < EPS);
}

#[test]
fn exit_width_follows_corner_width_change_within_limits() {
    assert!((exit_width_m(&corner(0.0)) - 10.0).abs() < EPS);
    assert!((exit_width_m(&corner(1.0)) - 13.0).abs() < EPS);
    assert!((exit_width_m(&corner(-1.0)) - 7.0).abs() < EPS);
    assert!((exit_width_m(&straight(10.0)) - 10.0).abs() < EPS);
    // A chicane ends at its set width, clamped to the limits.
    let wide = ElementSpec::Chicane(ChicaneSpec {
        width_m: 99.0,
        length_m: None,
        direction: ChicaneDirection::LeftRight,
        restriction: 0.5,
    });
    assert!((exit_width_m(&wide) - 20.0).abs() < EPS);
}

#[test]
fn an_element_started_before_a_pose_ends_on_it() {
    let end = Pose {
        x: 30.0,
        y: -12.0,
        heading: 0.7,
    };
    let element = corner(0.0);
    let start = start_before(&element, end);
    // Building the element from that start lands on the requested end.
    let spec = TrackSpec {
        elements: vec![element],
        start: Some(start),
        ..TrackSpec::default()
    };
    let layout = build_layout(&spec).expect("builds");
    let last = layout.samples[layout.samples.len() - 1].pose;
    assert!((last.x - end.x).abs() < 1e-3 && (last.y - end.y).abs() < 1e-3);
    assert!((last.heading - end.heading).abs() < 1e-6);
}

#[test]
fn rotation_about_a_pivot_keeps_the_pivot_still() {
    let start = Pose {
        x: 5.0,
        y: 2.0,
        heading: 0.3,
    };
    let pivot = (40.0, 25.0);
    let new_start = start_for_rotation(start, 0.2, 1.1, pivot);
    // The pivot, as an offset from the start in the unrotated layout, is the same for both rotations.
    let local = |s: Pose, r: f64| {
        let p = rotate_pose(
            Pose {
                x: pivot.0,
                y: pivot.1,
                heading: 0.0,
            },
            -r,
        );
        (p.x - s.x, p.y - s.y)
    };
    let (a, b) = (local(start, 0.2), local(new_start, 1.1));
    assert!((a.0 - b.0).abs() < EPS && (a.1 - b.1).abs() < EPS);
    assert_eq!(new_start.heading, start.heading);
}

#[test]
fn loop_gap_reports_distance_and_closability() {
    // A straight is open with a gap the length of the straight.
    let open = build_layout(&TrackSpec {
        elements: vec![straight(50.0)],
        ..TrackSpec::default()
    })
    .expect("builds");
    let gap = open.loop_gap();
    assert!((gap.distance_m - 50.0).abs() < 1e-6 && gap.heading_rad.abs() < EPS);
    assert!(!gap.can_close());
    // Ends that touch with matching headings can close.
    let touching = LoopGap {
        distance_m: 0.5,
        heading_rad: 0.01,
    };
    assert!(touching.can_close());
    let turned = LoopGap {
        distance_m: 0.5,
        heading_rad: 0.5,
    };
    assert!(!turned.can_close());
}
