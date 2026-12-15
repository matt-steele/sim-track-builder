//! Unit tests for best-fit placement.

use super::*;
use crate::layout::build::build_layout;
use crate::layout::spec::{ElementSpec, StraightSpec, TrackSpec};
use std::f64::consts::FRAC_PI_2;

/// Tolerance for positions and angles.
const EPS: f64 = 1e-9;

/// A straight of `length_m`.
fn straight(length_m: f64) -> ElementSpec {
    ElementSpec::Straight(StraightSpec {
        width_m: 10.0,
        length_m: Some(length_m),
    })
}

/// A layout of two straights, 100 m and 50 m, heading east from the origin.
fn two_straights() -> Layout {
    build_layout(&TrackSpec {
        elements: vec![straight(100.0), straight(50.0)],
        ..TrackSpec::default()
    })
    .expect("builds")
}

/// Pairs with unit weight, moving each of `from` by `motion`.
fn moved_pairs(from: &[PlanPoint], motion: RigidMotion) -> Vec<PointPair> {
    from.iter()
        .map(|&(x, y)| {
            let to = motion.apply(Pose { x, y, heading: 0.0 });
            PointPair {
                from: (x, y),
                to: (to.x, to.y),
                weight: 1.0,
            }
        })
        .collect()
}

/// Asserts two motions match.
fn assert_motion(a: RigidMotion, b: RigidMotion) {
    assert!((a.angle - b.angle).abs() < EPS, "{a:?} vs {b:?}");
    assert!(
        (a.dx - b.dx).abs() < EPS && (a.dy - b.dy).abs() < EPS,
        "{a:?} vs {b:?}"
    );
}

#[test]
fn identity_leaves_a_pose_alone() {
    let pose = Pose {
        x: 3.0,
        y: -4.0,
        heading: 1.0,
    };
    assert_eq!(RigidMotion::IDENTITY.apply(pose), pose);
}

#[test]
fn apply_turns_then_shifts() {
    let motion = RigidMotion {
        angle: FRAC_PI_2,
        dx: 10.0,
        dy: 0.0,
    };
    let moved = motion.apply(Pose {
        x: 1.0,
        y: 0.0,
        heading: 0.0,
    });
    assert!((moved.x - 10.0).abs() < EPS && (moved.y - 1.0).abs() < EPS);
    assert!((moved.heading - FRAC_PI_2).abs() < EPS);
}

#[test]
fn best_fit_recovers_an_exact_motion() {
    let motion = RigidMotion {
        angle: 0.7,
        dx: -12.0,
        dy: 5.5,
    };
    let points = [(0.0, 0.0), (10.0, 0.0), (10.0, 20.0), (-3.0, 7.0)];
    let fit = best_fit(&moved_pairs(&points, motion)).expect("fits");
    assert_motion(fit, motion);
}

#[test]
fn best_fit_of_unmoved_points_is_the_identity() {
    let points = [(1.0, 2.0), (5.0, -1.0), (4.0, 4.0)];
    let fit = best_fit(&moved_pairs(&points, RigidMotion::IDENTITY)).expect("fits");
    assert_motion(fit, RigidMotion::IDENTITY);
}

#[test]
fn best_fit_ignores_pairs_with_no_weight() {
    let mut pairs = moved_pairs(&[(0.0, 0.0), (10.0, 0.0)], RigidMotion::IDENTITY);
    pairs.push(PointPair {
        from: (0.0, 0.0),
        to: (500.0, 500.0),
        weight: 0.0,
    });
    assert_motion(best_fit(&pairs).expect("fits"), RigidMotion::IDENTITY);
}

#[test]
fn best_fit_splits_a_disagreement_by_weight() {
    // One point wants to move 10 m east, the other stays; three times the weight stays.
    let pairs = [
        PointPair {
            from: (0.0, 0.0),
            to: (10.0, 0.0),
            weight: 1.0,
        },
        PointPair {
            from: (0.0, 0.0),
            to: (0.0, 0.0),
            weight: 3.0,
        },
    ];
    let fit = best_fit(&pairs).expect("fits");
    assert!((fit.dx - 2.5).abs() < EPS && fit.dy.abs() < EPS && fit.angle.abs() < EPS);
}

#[test]
fn best_fit_refuses_nothing_to_fit() {
    assert_eq!(best_fit(&[]), None);
    let zero = PointPair {
        from: (0.0, 0.0),
        to: (1.0, 1.0),
        weight: 0.0,
    };
    assert_eq!(best_fit(&[zero]), None);
    let infinite = PointPair {
        weight: f64::INFINITY,
        ..zero
    };
    assert_eq!(best_fit(&[infinite]), None);
}

#[test]
fn best_fit_refuses_unusable_points() {
    let pair = PointPair {
        from: (f64::NAN, 0.0),
        to: (1.0, 1.0),
        weight: 1.0,
    };
    assert_eq!(best_fit(&[pair]), None);
}

#[test]
fn point_at_finds_the_nearest_sample_and_clamps() {
    let layout = two_straights();
    let (x, y) = layout.point_at(60.0);
    assert!((x - 60.0).abs() < 0.25 && y.abs() < EPS);
    assert_eq!(layout.point_at(-5.0), (0.0, 0.0));
    let (end_x, _) = layout.point_at(1e9);
    assert!((end_x - 150.0).abs() < EPS);
}

#[test]
fn point_at_of_a_zero_length_layout_is_the_first_sample() {
    let mut layout = two_straights();
    layout.length_m = 0.0;
    assert_eq!(layout.point_at(10.0), (0.0, 0.0));
}

#[test]
fn element_lengths_come_from_the_starts() {
    let layout = two_straights();
    assert!((layout.element_length_m(0) - 100.0).abs() < EPS);
    assert!((layout.element_length_m(1) - 50.0).abs() < EPS);
    assert!(layout.element_length_m(2).abs() < EPS);
}

#[test]
fn element_points_sit_in_the_middle_of_each_share() {
    let layout = two_straights();
    let points = layout.element_points(1, 2);
    assert_eq!(points.len(), 2);
    assert!((points[0].0 - 112.5).abs() < 0.25 && (points[1].0 - 137.5).abs() < 0.25);
    assert!(layout.element_points(5, 2).is_empty());
}

#[test]
fn point_at_interpolates_between_samples() {
    let layout = two_straights();
    // 60.1 m lies between samples; a straight east puts it at x = 60.1 exactly.
    let (x, y) = layout.point_at(60.1);
    assert!((x - 60.1).abs() < 1e-9 && y.abs() < EPS);
}

#[test]
fn point_at_of_a_single_sample_layout_is_that_sample() {
    let mut layout = two_straights();
    layout.samples.truncate(1);
    assert_eq!(layout.point_at(10.0), (0.0, 0.0));
}
