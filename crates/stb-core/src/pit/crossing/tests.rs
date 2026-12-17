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
    assert!(crossing_warnings(&shape.samples, &shape.crossings, &stadium()).is_empty());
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
    assert!(crossing_warnings(&shape.samples, &shape.crossings, &stadium()).is_empty());
}

#[test]
fn a_crossing_straight_onto_the_far_edge_has_no_room() {
    // Without the swing the exit cuts across and lies on the road to its merge.
    let mut spec = crossing_lane();
    spec.exit.points.clear();
    let shape = built(&spec);
    assert_eq!(shape.crossings.len(), 1);
    assert!(!shape.crossings[0].clear_of_ends());
    let warnings = crossing_warnings(&shape.samples, &shape.crossings, &stadium());
    assert!(matches!(
        warnings[..],
        [PitWarning::NoRoomToCross { end: PitEnd::Exit, room_m, .. }, ..] if room_m == 0.0
    ));
    assert!(shape.warnings.contains(&warnings[0]));
}

#[test]
fn a_higher_crossing_needs_more_room_than_the_swing_gives() {
    let mut spec = crossing_lane();
    spec.exit.clearance_m = 20.0;
    let shape = built(&spec);
    let warnings = crossing_warnings(&shape.samples, &shape.crossings, &stadium());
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

/// Samples one metre apart, in the given parts.
fn samples_in(parts: &[PitPart]) -> Vec<PitSample> {
    parts
        .iter()
        .enumerate()
        .map(|(i, &part)| PitSample {
            s: i as f64,
            pose: crate::layout::Pose {
                x: i as f64,
                y: 0.0,
                heading: 0.0,
            },
            half_width: 5.0,
            part,
        })
        .collect()
}

#[test]
fn limits_stop_at_the_merges_stretch_beside_the_road_and_at_the_body() {
    use PitPart::{Body, Entry, Exit};
    let parts = [
        Entry, Entry, Entry, Entry, Body, Body, Exit, Exit, Exit, Exit,
    ];
    let covers = [true, true, false, true, true, true, false, true, true, true];
    let a: Vec<Across> = covers.iter().map(|&c| across(10.0, c)).collect();
    let samples = samples_in(&parts);
    // Entry: its merge's run ends at sample 1; the body starts at 4.
    assert_eq!(limits(&a, &samples, PitEnd::Entry), (1, 4));
    // Exit: the body ends at 5; the exit merge's run starts at 7, not at the body
    // beside the road (the body is never part of a merge's run).
    assert_eq!(limits(&a, &samples, PitEnd::Exit), (5, 7));
    // A lane that never draws clear runs at grade from its merge to the body.
    let all: Vec<Across> = covers.iter().map(|_| across(10.0, true)).collect();
    assert_eq!(limits(&all, &samples, PitEnd::Entry), (3, 4));
    assert_eq!(limits(&all, &samples, PitEnd::Exit), (5, 6));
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

#[test]
fn a_body_near_the_track_does_not_stop_the_exit_ramps_short() {
    // The body 1 m off the track counts as beside the road, but it is no merge's run.
    let mut near = crossing_lane();
    near.anchor.gap_m = 1.0;
    let shape = built(&near);
    let c = shape.crossings[0];
    assert!(c.clear_of_ends(), "{c:?}");
    let exit_run = across_track(&shape.samples, &stadium())
        .iter()
        .rposition(|a| !a.covers)
        .unwrap();
    assert_eq!(c.grade_after, exit_run + 1);
}

#[test]
fn ramps_stop_at_the_body_however_high_the_bridge() {
    // A tall bridge's ramp would reach back over the boxes; its limit is the body's end.
    let mut tall = crossing_lane();
    tall.exit.clearance_m = 12.0;
    let shape = built(&tall);
    let c = shape.crossings[0];
    let last_body = shape
        .samples
        .iter()
        .rposition(|p| p.part == PitPart::Body)
        .unwrap();
    assert_eq!(c.grade_before, last_body);
    assert_eq!(shape.cramped_crossing(), Some(PitEnd::Exit));
}

#[test]
fn a_crossing_over_the_lap_start_is_found() {
    // The stadium's lap starts halfway along a straight that the exit crosses.
    let track = crate::pit::test_support::split_stadium();
    let mut spec = crossing_lane();
    spec.anchor.at.station.element = "e5".to_owned();
    spec.entry.at.station.element = "e5".to_owned();
    (
        spec.anchor.at.station.fraction,
        spec.entry.at.station.fraction,
    ) = (0.2, 0.0);
    spec.exit.at.station = crate::layout::Station::new("e1", 0.6);
    // A longer blend than the plain stadium's, so swing it out further.
    for p in &mut spec.exit.points {
        p.offset_m *= 1.5;
    }
    let ids: Vec<String> = (1..=5).map(|i| format!("e{i}")).collect();
    let shape = build_pit(&spec, &ids, &track).unwrap();
    assert_eq!(shape.crossings.len(), 1, "{:?}", shape.crossings);
    let c = shape.crossings[0];
    assert!(
        c.clear_of_ends() && shape.can_export(),
        "{:?}",
        shape.warnings
    );
    // It spans the lap start: plan x = 0 lies under it.
    let xs: Vec<f64> = shape.samples[c.first..=c.last]
        .iter()
        .map(|p| p.pose.x)
        .collect();
    assert!(
        xs.iter().any(|&x| x < 0.0) && xs.iter().any(|&x| x > 0.0),
        "{xs:?}"
    );
}
