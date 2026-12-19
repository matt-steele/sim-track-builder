//! Unit tests for where a crossing is and what fits it.

use super::super::crossing_warnings;
use super::*;
use crate::pit::CLEARANCE_STEP_M;
use crate::pit::PitEnd;
use crate::pit::test_support::{crossing_lane, ids, stadium};
use crate::pit::{PitShape, PitWarning, build_pit};

#[test]
fn a_crossing_is_placed_on_the_lap_and_meets_the_track_at_an_angle() {
    let track = stadium();
    let shape = build_pit(&crossing_lane(), &ids(), &track).unwrap();
    let c = shape.crossings[0];
    assert_eq!(c.end, PitEnd::Exit);
    let place = place_of(&shape.samples, &c, &track);
    // On the lap, and a real angle between the lane and the road.
    assert!(place.track_s >= 0.0 && place.track_s <= track.length_m);
    assert!((0.0..=90.0).contains(&place.angle_deg), "{place:?}");
}

#[test]
fn the_angle_is_the_acute_one_whichever_way_the_lane_runs() {
    let track = stadium();
    let mut shape = build_pit(&crossing_lane(), &ids(), &track).unwrap();
    let c = shape.crossings[0];
    let forward = place_of(&shape.samples, &c, &track).angle_deg;
    // Turning the lane's heading half a turn leaves the acute angle as it was.
    let mid = usize::midpoint(c.first, c.last);
    shape.samples[mid].pose.heading += std::f64::consts::PI;
    let back = place_of(&shape.samples, &c, &track).angle_deg;
    assert!((forward - back).abs() < 1e-9, "{forward} {back}");
}

#[test]
fn room_for_ramps_gives_the_bridge_that_fits_it() {
    // A ramp is 15 m long per metre of rise: 30 m of room lifts 2 m, under the least bridge.
    assert_eq!(fitting_clearance_m(30.0), None);
    let fits = fitting_clearance_m(90.0).unwrap();
    // 90 m of room needs 6 m: already a slider step.
    assert!((fits - 90.0 / ramp_length_m(1.0)).abs() < 1e-12);
    assert!(CLEARANCE_RANGE_M.contains(&fits));
    // A height between steps rounds down to the step below, so its ramps still fit.
    let room = 5.8 * ramp_length_m(1.0);
    let offered = fitting_clearance_m(room).unwrap();
    assert!((offered - 5.5).abs() < 1e-9, "{offered}");
    assert!(offered * ramp_length_m(1.0) <= room);
    // The lowest allowed height is itself a slider step, so it can be offered and set.
    let lowest = *CLEARANCE_RANGE_M.start();
    assert!((lowest / CLEARANCE_STEP_M).fract().abs() < 1e-9);
    assert_eq!(
        fitting_clearance_m(lowest * ramp_length_m(1.0)),
        Some(lowest)
    );
    // Plenty of room never offers more than the tallest bridge.
    assert_eq!(fitting_clearance_m(1.0e6), Some(*CLEARANCE_RANGE_M.end()));
}

#[test]
fn a_shallow_crossing_is_warned_about_and_a_square_one_is_not() {
    let track = stadium();
    let shape = build_pit(&crossing_lane(), &ids(), &track).unwrap();
    let c = shape.crossings[0];
    let angle = place_of(&shape.samples, &c, &track).angle_deg;
    // The fixture's swing is steep enough: no angle warning.
    assert!(angle >= MIN_CROSSING_ANGLE_DEG, "{angle}");
    let has_shallow = |s: &PitShape| {
        crossing_warnings(&s.samples, &s.crossings, &track)
            .iter()
            .any(|w| matches!(w, PitWarning::ShallowCrossing { .. }))
    };
    assert!(!has_shallow(&shape));
    // Turn the lane nearly along the track at the crossing: now it is shallow.
    let mut shallow = shape.clone();
    let mid = usize::midpoint(c.first, c.last);
    let along = track.track_at(place_of(&shape.samples, &c, &track).track_s);
    shallow.samples[mid].pose.heading = along.pose.heading + 0.1;
    assert!(has_shallow(&shallow));
}
