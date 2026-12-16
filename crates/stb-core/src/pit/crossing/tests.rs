//! Unit tests for finding where a pit lane crosses the track.

use super::*;
use crate::pit::test_support::{LOW_CLEARANCE_M, crossing_lane, ids, stadium};
use crate::pit::{PitShape, Side, build_pit};

/// `spec` built on the stadium.
fn built(spec: &PitLaneSpec) -> PitShape {
    build_pit(spec, &ids(), &stadium()).unwrap()
}

/// A sample `offset` metres across a 12 m road.
fn across(offset: f64, covers: bool) -> Across {
    Across {
        offset,
        road_half: 6.0,
        covers,
    }
}

#[test]
fn a_ramp_is_long_enough_for_its_steepest_grade() {
    // Eased in and out, the steepest grade is 1.5 times the mean.
    let length = ramp_length_m(5.0);
    assert!((5.0 / length * RAMP_EASE_FACTOR - MAX_RAMP_GRADE).abs() < 1e-12);
    assert_eq!(ramp_length_m(-1.0), 0.0);
}

#[test]
fn the_lane_beside_the_track_does_not_cross_it() {
    let spec = PitLaneSpec::beside("e1", 400.0, Side::Left);
    let shape = built(&spec);
    assert!(shape.crossings.is_empty());
    assert!(crossing_warnings(&shape.samples, &shape.crossings).is_empty());
}

#[test]
fn an_exit_swung_out_crosses_once_with_room_for_its_ramps() {
    let shape = built(&crossing_lane());
    assert_eq!(shape.crossings.len(), 1, "{:?}", shape.crossings);
    let c = shape.crossings[0];
    assert_eq!((c.end, c.clearance_m), (PitEnd::Exit, LOW_CLEARANCE_M));
    assert!(c.clear_of_ends());
    // Over the crossing the lane overlaps the road; its ends lie beside it.
    let track = stadium();
    let a = across_track(&shape.samples, &track);
    assert!(a[c.first..=c.last].iter().all(|x| x.covers));
    assert!(!a[c.first - 1].covers && !a[c.last + 1].covers);
    assert!(a[0].covers && a[a.len() - 1].covers);
    // From the left of the road to the right of it.
    assert!(a[c.first].offset > 0.0 && a[c.last].offset < 0.0);
    assert!(crossing_warnings(&shape.samples, &shape.crossings).is_empty());
}

#[test]
fn a_crossing_straight_onto_the_far_edge_has_no_room() {
    // Without the swing the exit cuts across and lies on the road to its merge.
    let mut spec = crossing_lane();
    spec.exit.points.clear();
    let shape = built(&spec);
    assert_eq!(shape.crossings.len(), 1);
    assert!(!shape.crossings[0].clear_of_ends());
    let warnings = crossing_warnings(&shape.samples, &shape.crossings);
    assert!(matches!(
        warnings[..],
        [PitWarning::NoRoomToCross { end: PitEnd::Exit, room_m, .. }] if room_m == 0.0
    ));
    assert!(shape.warnings.contains(&warnings[0]));
}

#[test]
fn a_higher_crossing_needs_more_room_than_the_swing_gives() {
    let mut spec = crossing_lane();
    spec.exit.clearance_m = 20.0;
    let shape = built(&spec);
    let warnings = crossing_warnings(&shape.samples, &shape.crossings);
    let [
        PitWarning::NoRoomToCross {
            room_m, needed_m, ..
        },
    ] = warnings[..]
    else {
        panic!("{warnings:?}");
    };
    assert!(room_m > 0.0 && room_m < needed_m);
    assert!((needed_m - ramp_length_m(20.0)).abs() < 1e-9);
}

#[test]
fn the_ends_held_at_grade_run_until_the_lane_draws_clear() {
    let a = [true, true, false, false, true, false, true].map(|covers| across(10.0, covers));
    assert_eq!(at_grade(&a), (1, 6));
    // A lane that never draws clear is held at grade from end to end.
    let all = [true, true].map(|covers| across(10.0, covers));
    assert_eq!(at_grade(&all), (1, 0));
}

#[test]
fn only_a_pass_near_the_centre_line_crosses() {
    assert!(passes_centre(&across(2.0, true), &across(-1.0, true)));
    assert!(!passes_centre(&across(2.0, true), &across(1.0, true)));
    // A jump to another stretch of track, far from both centre lines.
    assert!(!passes_centre(&across(40.0, false), &across(-40.0, false)));
}

#[test]
fn a_pass_belongs_to_the_blend_it_is_in() {
    assert_eq!(end_of(PitPart::Entry), PitEnd::Entry);
    assert_eq!(end_of(PitPart::Exit), PitEnd::Exit);
}

#[test]
fn a_crossing_is_clear_of_the_ends_only_strictly_between_them() {
    let c = Crossing {
        end: PitEnd::Entry,
        first: 10,
        last: 20,
        clearance_m: 5.0,
        grade_before: 9,
        grade_after: 21,
    };
    assert!(c.clear_of_ends());
    assert!(
        !Crossing {
            grade_before: 10,
            ..c
        }
        .clear_of_ends()
    );
    assert!(
        !Crossing {
            grade_after: 20,
            ..c
        }
        .clear_of_ends()
    );
}
