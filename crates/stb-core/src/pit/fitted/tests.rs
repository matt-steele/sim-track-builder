//! Unit tests for a new pit lane sized to its straight.

use super::*;
use crate::layout::{StraightSpec, build_layout, station_s};
use crate::pit::build_pit;
use crate::pit::test_support::{ids, stadium, stadium_spec};

/// A stadium whose first straight is cut in two at its middle and rotated, so the
/// lap starts halfway along a straight: ids `e1` to `e5`, `e1` and `e5` the halves.
fn split_stadium() -> TrackSpec {
    let mut spec = stadium_spec();
    let half = ElementSpec::Straight(StraightSpec {
        width_m: crate::pit::test_support::ROAD_WIDTH_M,
        length_m: Some(crate::pit::test_support::STRAIGHT_M / 2.0),
    });
    spec.elements[0] = half.clone();
    spec.elements.push(half);
    spec
}

/// Element ids `e1` to `e<n>`.
fn ids_of(n: usize) -> Vec<String> {
    (1..=n).map(|i| format!("e{i}")).collect()
}

#[test]
fn a_straight_between_hairpins_is_its_own_run() {
    let (spec, track) = (stadium_spec(), stadium());
    assert_eq!(
        straight_run(&spec, &track, 0),
        (0.0, track.element_starts[1])
    );
    // A sharp corner is a run of its own length.
    let (from, to) = straight_run(&spec, &track, 1);
    assert!((to - from - track.element_length_m(1)).abs() < 1e-9);
}

#[test]
fn runs_grow_over_kinks_and_round_the_lap_start() {
    // The split stadium's straight runs from half a straight before the line to half after.
    let spec = split_stadium();
    let track = build_layout(&spec).unwrap();
    let (from, to) = straight_run(&spec, &track, 0);
    assert!((from + 200.0).abs() < 1e-6 && (to - 200.0).abs() < 1e-6);
    // A gentle kink joins two straights; on an open layout the run stops at the ends.
    let mut kinked = stadium_spec();
    kinked.closed = false;
    if let ElementSpec::Corner(c) = &mut kinked.elements[1] {
        c.turn_deg = MAX_KINK_DEG / 2.0;
    }
    let open = build_layout(&kinked).unwrap();
    let (from, to) = straight_run(&kinked, &open, 0);
    assert!(from.abs() < 1e-9 && (to - open.element_starts[3]).abs() < 1e-6);
}

#[test]
fn a_long_straight_gets_a_body_for_its_boxes_and_merges_on_its_side() {
    let (spec, track) = (stadium_spec(), stadium());
    let pit = PitLaneSpec::fitted(&spec, &ids(), &track, 0, Side::Left);
    let shape = build_pit(&pit, &ids(), &track).unwrap();
    // Every box fits, the body is about what they need, and nothing warns.
    assert_eq!(shape.boxes.len(), pit.boxes.count);
    let body = shape.body_end_s - shape.body_start_s;
    assert!(
        (body - boxes_need_m(&pit.boxes)).abs() < 1.0,
        "body {body} m"
    );
    assert!(shape.warnings.is_empty(), "{:?}", shape.warnings);
    // Entry before the body before the exit, all on the lane's side of one straight.
    let s = |p: &TrackPoint| station_s(&p.station, &ids(), &track).unwrap();
    assert!(s(&pit.entry.at) < s(&pit.anchor.at) && s(&pit.anchor.at) < s(&pit.exit.at));
    for p in [&pit.entry.at, &pit.anchor.at, &pit.exit.at] {
        assert_eq!((p.side, p.station.element.as_str()), (Side::Left, "e1"));
    }
}

#[test]
fn a_straight_across_the_lap_start_puts_the_entry_before_the_line() {
    let spec = split_stadium();
    let track = build_layout(&spec).unwrap();
    let pit = PitLaneSpec::fitted(&spec, &ids_of(5), &track, 0, Side::Left);
    assert_eq!(pit.entry.at.station.element, "e5");
    let shape = build_pit(&pit, &ids_of(5), &track).unwrap();
    assert_eq!(shape.boxes.len(), pit.boxes.count);
}

#[test]
fn a_middling_straight_tightens_its_blends_before_losing_boxes() {
    // 300 m: too short for the gentlest blends and every box, long enough with tighter blends.
    let mut spec = stadium_spec();
    if let ElementSpec::Straight(s) = &mut spec.elements[0] {
        s.length_m = Some(300.0);
    }
    spec.closed = false;
    let track = build_layout(&spec).unwrap();
    let pit = PitLaneSpec::fitted(&spec, &ids(), &track, 0, Side::Left);
    let shape = build_pit(&pit, &ids(), &track).unwrap();
    assert_eq!(shape.boxes.len(), pit.boxes.count);
    assert!(shape.warnings.is_empty(), "{:?}", shape.warnings);
}

/// The stadium with its first straight `length_m` long, open so nothing wraps.
fn short_straight(length_m: f64) -> (TrackSpec, Layout) {
    let mut spec = stadium_spec();
    if let ElementSpec::Straight(s) = &mut spec.elements[0] {
        s.length_m = Some(length_m);
    }
    spec.closed = false;
    let track = build_layout(&spec).unwrap();
    (spec, track)
}

#[test]
fn a_short_straight_is_squeezed_to_fit_without_warnings() {
    // 100 m and the 48 m preset's length: fewer boxes, no tapers, nothing overshooting.
    for length in [200.0, 150.0, 100.0, 80.0, 60.0, 48.0] {
        let (spec, track) = short_straight(length);
        let pit = PitLaneSpec::fitted(&spec, &ids(), &track, 0, Side::Right);
        let shape = build_pit(&pit, &ids(), &track).unwrap();
        assert!(pit.boxes.count < 12, "{length}: {}", pit.boxes.count);
        assert_eq!(shape.boxes.len(), pit.boxes.count, "{length}");
        assert!(shape.warnings.is_empty(), "{length}: {:?}", shape.warnings);
        // Entry and exit stay on the straight.
        let s = |p: &TrackPoint| station_s(&p.station, &ids(), &track).unwrap();
        assert!(s(&pit.entry.at) >= -1e-6 && s(&pit.exit.at) <= length + 1e-6);
    }
}

#[test]
fn a_straight_with_no_room_falls_back_to_the_element_default() {
    let (spec, track) = short_straight(30.0);
    let pit = PitLaneSpec::fitted(&spec, &ids(), &track, 0, Side::Right);
    assert_eq!(pit, PitLaneSpec::beside("e1", 30.0, Side::Right));
}

#[test]
fn body_windows_centre_then_keep_inside() {
    assert_eq!(body_window((0.0, 100.0), 50.0, 20.0), (40.0, 60.0));
    assert_eq!(body_window((0.0, 100.0), 5.0, 20.0), (0.0, 20.0));
    assert_eq!(body_window((0.0, 100.0), 95.0, 20.0), (80.0, 100.0));
    assert_eq!(body_window((0.0, 10.0), 5.0, 20.0), (0.0, 10.0));
}

#[test]
fn room_and_box_needs_follow_the_settings() {
    let mut pit = PitLaneSpec::beside("e1", 300.0, Side::Left);
    assert!((boxes_need_m(&pit.boxes) - (2.0 * 20.0 + 11.0 * 10.0)).abs() < 1e-9);
    // A wider gap needs a longer blend; no step at all still leaves the shortest blend.
    let near = merge_room_m(&pit, BLEND_RADIUS_M);
    assert!(merge_room_m(&pit, MIN_BLEND_RADIUS_M) < near);
    pit.anchor.gap_m = 30.0;
    assert!(merge_room_m(&pit, BLEND_RADIUS_M) > near);
    pit.anchor.gap_m = 0.0;
    let shortest = merge_room_m(&pit, BLEND_RADIUS_M) - pit.entry.taper_m;
    assert!((shortest - MIN_BLEND_M).abs() < 1e-9);
    assert!(straight_like(&stadium_spec().elements[0]));
}

#[test]
fn stations_wrap_onto_the_lap() {
    let track = stadium();
    let a = station_on(&track, &ids(), -10.0).unwrap();
    assert_eq!(a.element, "e4");
    assert!(length_of(&[]).abs() < 1e-12);
}
