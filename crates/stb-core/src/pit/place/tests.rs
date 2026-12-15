use super::*;
use crate::pit::test_support::{ROAD_WIDTH_M, STRAIGHT_M, ids, stadium};

/// A point on element `element` at `fraction`, on `side`.
fn point(element: &str, fraction: f64, side: Side) -> TrackPoint {
    TrackPoint {
        station: crate::layout::Station::new(element, fraction),
        side,
    }
}

#[test]
fn stations_add_the_element_start_and_its_share() {
    let track = stadium();
    let s = station_of(&point("e1", 0.25, Side::Left), &ids(), &track).unwrap();
    assert!((s - 0.25 * STRAIGHT_M).abs() < 1e-6);
    let s = station_of(&point("e3", 0.0, Side::Left), &ids(), &track).unwrap();
    assert!((s - track.element_starts[2]).abs() < 1e-9);
    assert!(station_of(&point("e9", 0.0, Side::Left), &ids(), &track).is_none());
}

#[test]
fn closed_tracks_wrap_and_open_ones_clamp() {
    let track = stadium();
    let a = track_at_wrapped(&track, -10.0).pose;
    let b = track_at_wrapped(&track, track.length_m - 10.0).pose;
    assert!((a.x - b.x).abs() < 1e-6 && (a.y - b.y).abs() < 1e-6);
    let mut open = track.clone();
    open.closed = false;
    assert_eq!(track_at_wrapped(&open, -10.0).pose, open.samples[0].pose);
}

#[test]
fn beside_track_sits_outside_the_named_edge() {
    let track = stadium();
    // The first straight heads east from the origin, so left is north.
    let left = beside_track(&track, 100.0, Side::Left, 3.0);
    assert!((left.y - (ROAD_WIDTH_M / 2.0 + 3.0)).abs() < 1e-6);
    let right = beside_track(&track, 100.0, Side::Right, 0.0);
    assert!((right.y + ROAD_WIDTH_M / 2.0).abs() < 1e-6);
    assert!((left.heading - track.track_at(100.0).pose.heading).abs() < 1e-12);
}
