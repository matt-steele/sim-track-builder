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
    let flat = crossing_angle_deg(&spec, &ids(), &track, PitEnd::Exit).unwrap();
    spec.exit.leave_deg = 20.0;
    let turned = crossing_angle_deg(&spec, &ids(), &track, PitEnd::Exit).unwrap();
    assert!(turned > flat, "{flat} {turned}");
}

#[test]
fn no_crossing_at_an_end_gives_no_angle() {
    // The entry of the fixture stays on its own side of the track.
    let angle = crossing_angle_deg(&crossing_lane(), &ids(), &stadium(), PitEnd::Entry);
    assert_eq!(angle, None);
}

#[test]
fn the_steering_angle_is_the_smallest_that_reaches_the_minimum() {
    let track = stadium();
    let mut spec = lane_with_swing(0.3);
    let leave = steering_leave_deg(&spec, &ids(), &track, PitEnd::Exit).unwrap();
    assert!(LEAVE_RANGE_DEG.contains(&leave) && leave > 0.0, "{leave}");
    // At that angle the crossing is steep enough; one step lower it is not.
    spec.exit.leave_deg = leave;
    let angle = crossing_angle_deg(&spec, &ids(), &track, PitEnd::Exit).unwrap();
    assert!(angle >= MIN_CROSSING_ANGLE_DEG, "{angle}");
    spec.exit.leave_deg = leave - LEAVE_STEP_DEG;
    let below = crossing_angle_deg(&spec, &ids(), &track, PitEnd::Exit).unwrap();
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
