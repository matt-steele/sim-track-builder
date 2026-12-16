//! Unit tests for the body that runs beside the road.

use super::*;
use crate::layout::{Pose, TrackSpec, build_layout, effective_length_m};
use crate::pit::beside_track;
use crate::pit::test_support::{STRAIGHT_M, stadium};

/// Width of the test lanes, metres.
const LANE_W: f64 = 10.0;
/// Distance from the road's centre to the lane's, metres.
const OFFSET_M: f64 = 23.0;

/// How far the end of `elements`, laid from beside the road at `from_s`, lands from
/// the point beside the road at `to_s`, metres.
fn end_miss(
    track: &Layout,
    (from_s, to_s): (f64, f64),
    side: Side,
    elements: Vec<ElementSpec>,
) -> f64 {
    let beyond = OFFSET_M - track.track_at(0.0).half_width;
    let start = beside_track(track, from_s, side, beyond);
    let lane = build_layout(&TrackSpec {
        elements,
        start: Some(start),
        rotation_rad: None,
        closed: false,
    })
    .unwrap();
    let end = lane.samples[lane.samples.len() - 1].pose;
    let want: Pose = beside_track(track, to_s, side, beyond);
    (end.x - want.x).hypot(end.y - want.y)
}

#[test]
fn a_straight_stretch_is_one_straight() {
    let track = stadium();
    let elements = mirrored(&track, (50.0, 250.0), Side::Left, OFFSET_M, LANE_W);
    assert_eq!(elements.len(), 1);
    assert!((effective_length_m(&elements[0]) - 200.0).abs() < 1e-6);
}

/// The stadium opened out, its hairpins turned into kinks of `deg` degrees.
fn kinked(deg: f64) -> Layout {
    let mut spec = crate::pit::test_support::stadium_spec();
    spec.closed = false;
    for element in &mut spec.elements {
        if let ElementSpec::Corner(c) = element {
            c.turn_deg = deg;
        }
    }
    build_layout(&spec).unwrap()
}

#[test]
fn a_lane_past_kinks_stays_beside_the_road_inside_and_out() {
    // From the first straight, past a kink and along the second straight.
    for deg in [8.0, 14.0] {
        let track = kinked(deg);
        let stretch = (STRAIGHT_M - 40.0, track.element_starts[2] + 40.0);
        for side in [Side::Left, Side::Right] {
            let elements = mirrored(&track, stretch, side, OFFSET_M, LANE_W);
            assert!(elements.iter().any(|e| matches!(e, ElementSpec::Corner(_))));
            let miss = end_miss(&track, stretch, side, elements);
            assert!(miss < 0.3, "{deg}° {side:?} lane ends {miss} m off");
        }
    }
}

#[test]
fn a_lane_round_a_hairpin_ends_near_the_road() {
    // An eased hairpin is matched by a round corner: close, not exact.
    let track = stadium();
    let stretch = (STRAIGHT_M - 40.0, track.element_starts[2] + 40.0);
    for side in [Side::Left, Side::Right] {
        let elements = mirrored(&track, stretch, side, OFFSET_M, LANE_W);
        assert!(end_miss(&track, stretch, side, elements) < 2.5);
    }
}

#[test]
fn stretches_run_on_past_the_lap_start() {
    // 50 m either side of the start line on the closed stadium: cut at the line, then joined.
    let track = stadium();
    assert_eq!(element_cuts(&track, (-50.0, 50.0)), vec![0.0]);
    let elements = mirrored(&track, (-50.0, 50.0), Side::Left, OFFSET_M, LANE_W);
    assert!(end_miss(&track, (-50.0, 50.0), Side::Left, elements) < 0.5);
    // An open layout has one lap only.
    let mut open = track.clone();
    open.closed = false;
    assert_eq!(element_cuts(&open, (-50.0, 50.0)), vec![0.0]);
    assert_eq!(element_cuts(&open, (10.0, 20.0)), Vec::<f64>::new());
}

#[test]
fn corners_sit_between_straights_that_keep_their_tangents() {
    // A 400 m radius bend, far past the widest corner of a 10 m lane: long lead straights.
    let turn = 0.2;
    let parts = piece(400.0 * turn, turn, Side::Right, OFFSET_M, LANE_W);
    assert!(matches!(
        parts[..],
        [
            ElementSpec::Straight(_),
            ElementSpec::Corner(_),
            ElementSpec::Straight(_)
        ]
    ));
    assert!(lead(&parts) > 1.0);
    // A bend inside the range has no lead to speak of.
    let parts = piece(40.0 * turn, turn, Side::Left, OFFSET_M, LANE_W);
    assert!(lead(&parts).abs() < 1e-6);
    // A sliver turned too little for a corner's shortest length takes some off its neighbours.
    let parts = piece(0.5, 0.01, Side::Left, OFFSET_M, LANE_W);
    assert!(lead(&parts) < 0.0);
}

/// The set length of the straight that leads into a piece's corner, metres.
fn lead(parts: &[ElementSpec]) -> f64 {
    match &parts[0] {
        ElementSpec::Straight(s) => s.length_m.unwrap(),
        ElementSpec::Corner(_) => panic!("a piece starts with its lead straight"),
    }
}

#[test]
fn unturned_pieces_are_straights() {
    assert!(matches!(
        piece(30.0, 0.0, Side::Left, OFFSET_M, LANE_W)[..],
        [ElementSpec::Straight(_)]
    ));
}

#[test]
fn joining_merges_straights_and_drops_short_ones() {
    let corner = piece(60.0, 1.0, Side::Left, OFFSET_M, LANE_W).remove(1);
    let out = joined(vec![
        straight(LANE_W, 5.0),
        straight(LANE_W, 6.0),
        straight(LANE_W, -2.0),
        corner.clone(),
        straight(LANE_W, 0.2),
        corner,
    ]);
    assert_eq!(out.len(), 3);
    assert!((effective_length_m(&out[0]) - 9.0).abs() < 1e-9);
}
