//! Tests for [`super::Laps`].

use super::*;
use crate::export::intermediate::test_support::{open_road, rich};
use crate::layout::Station;

#[test]
fn lap_distances_wrap_round_a_circuit() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    // Step 1: every wrapped distance is within one lap.
    assert!(laps.is_closed());
    for s in [0.0, 100.0, laps.lap_m() * 3.5, -5.0] {
        let wrapped = laps.lap_s(s);
        assert!((0.0..laps.lap_m()).contains(&wrapped), "{s} -> {wrapped}");
    }
}

#[test]
fn an_open_road_does_not_wrap() {
    let b = open_road();
    let laps = Laps::new(&b.editor, &b.detail.road);
    assert!(!laps.is_closed());
    // The lap starts where the layout does, so distances are unchanged.
    assert!((laps.lap_s(123.4) - 123.4).abs() < 1e-9);
    assert!((laps.lap_s(-1.0) + 1.0).abs() < 1e-9);
}

#[test]
fn a_station_has_a_lap_distance_and_a_track_reference() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    let first = &b.editor.document().ids()[0];
    let station = Station::new(first, 0.5);
    // Step 1: the distance is on the lap.
    let s = laps.station_s(&station).expect("on the layout");
    assert!((0.0..laps.lap_m()).contains(&s));
    // Step 2: the reference names the element, the fraction and that distance.
    let r = laps.track_ref(&station).expect("on the layout");
    assert_eq!(r["element"], first.as_str());
    assert_eq!(r["fraction"], 0.5);
    assert!((r["s"].as_f64().unwrap() - s).abs() < 1e-3);
}

#[test]
fn a_station_off_the_layout_is_refused() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    let nowhere = Station::new("no_such_element", 0.5);
    assert!(laps.station_s(&nowhere).is_err());
    assert!(laps.track_ref(&nowhere).is_err());
    assert!(laps.range(&nowhere, &nowhere).is_err());
}

#[test]
fn a_range_may_wrap_over_the_start_line() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    // A span that begins 10 m before the end of the lap and runs 30 m wraps.
    let wrapped = laps.span(laps.lap_m() - 10.0, 30.0);
    assert!(wrapped[1].as_f64().unwrap() < wrapped[0].as_f64().unwrap());
    // A span inside the lap does not.
    let inside = laps.span(10.0, 30.0);
    assert_eq!(inside, Laps::range_s(10.0, 40.0));
}

#[test]
fn an_open_road_span_runs_on_without_wrapping() {
    let b = open_road();
    let laps = Laps::new(&b.editor, &b.detail.road);
    assert_eq!(laps.span(10.0, 30.0), Laps::range_s(10.0, 40.0));
}

#[test]
fn every_distance_is_in_some_element_and_the_ranges_cover_the_layout() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    let ids = b.editor.document().ids();
    // Step 1: the element at any distance is one of the layout's.
    for s in [0.0, 50.0, laps.lap_m() / 2.0, laps.lap_m() - 0.1] {
        assert!(ids.iter().any(|id| id == laps.element_at(s)));
    }
    // Step 2: one range per element, and the lengths add up to the layout's.
    let ranges = laps.element_ranges();
    assert_eq!(ranges.len(), ids.len());
    let total: f64 = ranges.iter().map(|(_, length)| length).sum();
    assert!((total - b.editor.layout().length_m).abs() < 1e-6);
}
