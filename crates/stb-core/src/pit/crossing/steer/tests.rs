//! Unit tests for steering a shallow crossing.

use super::*;
use crate::pit::PitEnd;
use crate::pit::build_pit;
use crate::pit::test_support::{crossing_lane, ids, stadium};

/// The fixture lane with its exit blend's swing scaled by `swing`, so a small one
/// crosses shallowly.
fn lane_with_swing(swing: f64) -> PitLaneSpec {
    let mut spec = crossing_lane();
    for point in &mut spec.exit.points {
        point.offset_m *= swing;
    }
    spec
}

#[test]
fn the_crossing_angle_grows_with_the_leave_angle() {
    let track = stadium();
    let mut spec = lane_with_swing(0.3);
    let flat = angle_of(&spec, &track);
    spec.exit.leave_deg = 20.0;
    let turned = angle_of(&spec, &track);
    assert!(turned > flat, "{flat} {turned}");
}

/// The exit crossing's angle in `spec`.
fn angle_of(spec: &PitLaneSpec, track: &Layout) -> f64 {
    match trial(spec, &ids(), track, PitEnd::Exit) {
        Trial::Angle(a) => a,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_trial_is_unbuildable_with_no_crossing_or_has_an_angle() {
    let track = stadium();
    // The entry of the fixture stays on its own side of the track.
    assert_eq!(
        trial(&crossing_lane(), &ids(), &track, PitEnd::Entry),
        Trial::NoCrossing
    );
    // A place that names a missing element cannot be built.
    let mut broken = crossing_lane();
    broken.anchor.at.station.element = "missing".to_owned();
    assert_eq!(
        trial(&broken, &ids(), &track, PitEnd::Exit),
        Trial::Unbuildable
    );
    assert!(matches!(
        trial(&crossing_lane(), &ids(), &track, PitEnd::Exit),
        Trial::Angle(_)
    ));
}

#[test]
fn only_a_missing_or_steep_crossing_is_square() {
    assert!(Trial::NoCrossing.is_square());
    assert!(Trial::Angle(MIN_CROSSING_ANGLE_DEG).is_square());
    assert!(!Trial::Angle(MIN_CROSSING_ANGLE_DEG - 1.0).is_square());
    assert!(!Trial::Unbuildable.is_square());
}

#[test]
fn no_crossing_at_the_end_needs_no_steering() {
    let spec = crossing_lane();
    assert_eq!(
        steering_leave_deg(&spec, &ids(), &stadium(), PitEnd::Entry),
        Some(0.0)
    );
}

#[test]
fn the_steering_angle_is_the_smallest_that_reaches_the_minimum() {
    let track = stadium();
    let mut spec = lane_with_swing(0.3);
    let leave = steering_leave_deg(&spec, &ids(), &track, PitEnd::Exit).unwrap();
    assert!(LEAVE_RANGE_DEG.contains(&leave) && leave > 0.0, "{leave}");
    // At that angle the crossing is steep enough; one step lower it is not.
    spec.exit.leave_deg = leave;
    let angle = angle_of(&spec, &track);
    assert!(angle >= MIN_CROSSING_ANGLE_DEG, "{angle}");
    spec.exit.leave_deg = leave - LEAVE_STEP_DEG;
    let below = angle_of(&spec, &track);
    assert!(below < MIN_CROSSING_ANGLE_DEG, "{below}");
}

#[test]
fn a_steep_enough_crossing_needs_no_more_than_its_own_angle() {
    let spec = crossing_lane();
    let own = spec.exit.leave_deg;
    assert_eq!(
        steering_leave_deg(&spec, &ids(), &stadium(), PitEnd::Exit),
        Some(own)
    );
}

#[test]
fn a_crossing_no_leave_angle_can_square_gets_none() {
    let spec = lane_with_swing(0.1);
    assert_eq!(
        steering_leave_deg(&spec, &ids(), &stadium(), PitEnd::Exit),
        None
    );
}

#[test]
fn built_warnings_name_the_leave_angle_to_use() {
    let track = stadium();
    let shape = build_pit(&lane_with_swing(0.3), &ids(), &track).unwrap();
    let steer = shape.warnings.iter().find_map(|w| match w {
        PitWarning::ShallowCrossing {
            steer_leave_deg, ..
        } => Some(*steer_leave_deg),
        _ => None,
    });
    assert!(matches!(steer, Some(Some(_))), "{steer:?}");
    // And with no way to steer, the warning says so.
    let hopeless = build_pit(&lane_with_swing(0.1), &ids(), &track).unwrap();
    let text = hopeless
        .warnings
        .iter()
        .map(ToString::to_string)
        .collect::<String>();
    assert!(text.contains("no Leave angle is enough"), "{text}");
}

#[test]
fn steering_leaves_other_warnings_alone() {
    let track = stadium();
    let spec = crossing_lane();
    let mut shape = build_pit(&spec, &ids(), &track).unwrap();
    let before = shape.warnings.clone();
    steer_shallow(&mut shape, &spec, &ids(), &track);
    assert_eq!(shape.warnings, before);
}

#[test]
fn a_lane_that_cannot_be_built_is_not_steered() {
    let mut broken = crossing_lane();
    broken.anchor.at.station.element = "missing".to_owned();
    assert_eq!(
        steering_leave_deg(&broken, &ids(), &stadium(), PitEnd::Exit),
        None
    );
}
