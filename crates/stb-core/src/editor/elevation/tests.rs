//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::pit::test_support::{STRAIGHT_M, ids, stadium, stadium_spec};
use crate::surface::RoadSurface;

/// A linked point on `element`, `fraction` along it, `height` high.
fn point(id: &str, element: &str, fraction: f64, height: f64) -> ElevationPoint {
    ElevationPoint {
        id: id.to_owned(),
        at: Station::new(element, fraction),
        left_m: height,
        right_m: height,
        linked: true,
        auto: false,
        hold_m: None,
        falloff_m: None,
    }
}

/// The stadium document with the given points.
fn document(points: Vec<ElevationPoint>) -> Document {
    let mut doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    doc.elevation = points;
    doc
}

#[test]
fn height_is_the_mean_of_the_edges() {
    // A split point's centre is halfway between its edges.
    let mut p = point("h1", "e1", 0.5, 0.0);
    (p.left_m, p.right_m) = (4.0, 2.0);
    assert_eq!(p.height_m(), 3.0);
}

#[test]
fn ends_wrap_on_a_circuit_and_hold_on_an_open_section() {
    // The stadium is closed; opening it holds the ends.
    let layout = stadium();
    assert_eq!(
        ends_for(&layout),
        Ends::Periodic {
            period: layout.length_m
        }
    );
    let mut open = layout;
    open.closed = false;
    assert_eq!(ends_for(&open), Ends::Clamped);
}

#[test]
fn lap_s_wraps_a_circuits_end_to_its_start() {
    // The end of the last element is the start line on a circuit, but not on an open section.
    let layout = stadium();
    assert_eq!(
        lap_s(&Station::new("e1", 0.5), &ids(), &layout),
        Some(STRAIGHT_M / 2.0)
    );
    assert!(
        lap_s(&Station::new("e4", 1.0), &ids(), &layout)
            .unwrap()
            .abs()
            < 1e-9
    );
    assert_eq!(lap_s(&Station::new("e9", 0.5), &ids(), &layout), None);
    let mut open = layout.clone();
    open.closed = false;
    let end = lap_s(&Station::new("e4", 1.0), &ids(), &open).unwrap();
    assert!((end - layout.length_m).abs() < 1e-9);
}

#[test]
fn resolve_sorts_skips_missing_elements_and_drops_repeats() {
    // e3 comes after e1; e9 is not on the track; e4's end repeats e1's start.
    let points = vec![
        point("h1", "e3", 0.5, 5.0),
        point("h2", "e1", 0.0, 1.0),
        point("h3", "e9", 0.5, 9.0),
        point("h4", "e4", 1.0, 7.0),
    ];
    let anchors = resolve(&points, &ids(), &stadium());
    assert_eq!(anchors.len(), 2);
    assert_eq!(anchors[0].left_m, 1.0);
    assert_eq!(anchors[1].left_m, 5.0);
}

#[test]
fn the_baseline_passes_through_the_points() {
    // Each point's height is the road's height at its place.
    let layout = stadium();
    let doc = document(vec![
        point("h1", "e1", 0.5, 4.0),
        point("h2", "e3", 0.5, -2.0),
    ]);
    let baseline = doc.elevation_baseline(&layout).unwrap();
    assert!((baseline.section(STRAIGHT_M / 2.0).left_m - 4.0).abs() < 1e-9);
    assert_eq!(doc.elevation_points().len(), 2);
    // No points: level at zero.
    let flat = document(Vec::new()).elevation_baseline(&layout).unwrap();
    assert_eq!(flat.section(10.0).left_m, 0.0);
}

#[test]
fn saving_and_opening_keeps_the_points() {
    // A document with points round-trips through a file.
    let mut doc = document(vec![point("h1", "e1", 0.25, 3.0)]);
    doc.elevation[0].linked = false;
    doc.elevation[0].right_m = 1.0;
    let text = doc.to_file_text("hill", "2026-12-15T00:00:00Z");
    assert!(text.contains(ELEVATION_FIELD));
    let back = open_file(&text).unwrap();
    assert_eq!(back.elevation_points(), doc.elevation_points());
    assert!(!back.meta().scenario_extras.contains_key(ELEVATION_FIELD));
    // A level track writes no field.
    let level = document(Vec::new()).to_file_text("flat", "2026-12-15T00:00:00Z");
    assert!(!level.contains(ELEVATION_FIELD));
}

#[test]
fn unreadable_or_misplaced_points_stay_as_extras() {
    // A field that doesn't fit this track is kept as read, untouched.
    let ids = ids();
    for bad in [
        json!("not a list"),
        json!([{"id": "h1", "element": "e9", "fraction": 0.5, "leftM": 1, "rightM": 1, "linked": true}]),
        json!([{"id": "h1", "element": "e1", "fraction": 1.5, "leftM": 1, "rightM": 1, "linked": true}]),
    ] {
        let mut extras = Map::new();
        extras.insert(ELEVATION_FIELD.to_owned(), bad.clone());
        assert!(take_elevation(&mut extras, &ids).is_empty());
        assert_eq!(extras.get(ELEVATION_FIELD), Some(&bad));
    }
    // No field: no points, nothing changes.
    let mut none = Map::new();
    assert!(take_elevation(&mut none, &ids).is_empty());
    // A good field is taken out.
    let mut good = Map::new();
    good.insert(
        ELEVATION_FIELD.to_owned(),
        json!([{"id": "h1", "element": "e2", "fraction": 0.5, "leftM": 2, "rightM": 1, "linked": false}]),
    );
    let points = take_elevation(&mut good, &ids);
    assert_eq!(points[0].at, Station::new("e2", 0.5));
    assert!(good.is_empty());
}
