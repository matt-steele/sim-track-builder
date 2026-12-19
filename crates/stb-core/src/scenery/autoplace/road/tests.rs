//! Unit tests for the parent module.
use super::*;
use crate::pit::test_support::stadium;

/// A straight road along east, 10 m wide, 100 m long, open.
pub(in crate::scenery::autoplace) fn straight_road() -> RoadView {
    let stations = (0..=10)
        .map(|i| {
            let x = f64::from(i) * 10.0;
            Station {
                s: x,
                left: (x, 5.0),
                right: (x, -5.0),
            }
        })
        .collect();
    RoadView {
        lap_m: 100.0,
        closed: false,
        stations,
        corners: Vec::new(),
        start_s: 20.0,
        pit_side: Side::Right,
        main: (0.0, 100.0),
    }
}

#[test]
fn edges_interpolate_between_stations_and_clip_on_an_open_road() {
    let road = straight_road();
    assert_eq!(road.edge(25.0, Side::Left), (25.0, 5.0));
    assert_eq!(road.edge(25.0, Side::Right), (25.0, -5.0));
    assert_eq!(road.edge(500.0, Side::Left), (100.0, 5.0));
    assert!((road.width(40.0) - 10.0).abs() < 1e-9);
    assert_eq!(road.middle(40.0), (40.0, 0.0));
}

#[test]
fn frames_point_outward_and_along_the_road() {
    let frame = straight_road().frame(50.0, Side::Left);
    assert_eq!(frame.edge, (50.0, 5.0));
    assert!((frame.normal.1 - 1.0).abs() < 1e-9);
    assert!((frame.forward.0 - 1.0).abs() < 1e-9);
}

#[test]
fn wrap_and_gap_follow_the_lap_on_a_circuit_only() {
    let mut road = straight_road();
    assert!((road.gap(90.0, 10.0) + 80.0).abs() < 1e-9);
    road.closed = true;
    assert!((road.wrap(110.0) - 10.0).abs() < 1e-9);
    assert!((road.gap(90.0, 10.0) - 20.0).abs() < 1e-9);
}

#[test]
fn the_main_straight_holds_distances_inside_it() {
    let mut road = straight_road();
    road.main = (10.0, 60.0);
    assert!(road.on_main(30.0));
    assert!(!road.on_main(80.0));
}

#[test]
fn corners_have_a_radius_and_an_outside() {
    let corner = Corner {
        start_s: 0.0,
        end_s: 100.0,
        turn_deg: 90.0,
        left: true,
        approach_m: 200.0,
    };
    assert!((corner.radius_m(1_000.0) - 100.0 / 90f64.to_radians()).abs() < 1e-9);
    assert_eq!(corner.outside(), Side::Right);
    let none = Corner {
        turn_deg: 0.0,
        ..corner
    };
    assert!(none.radius_m(1_000.0).is_infinite());
    assert_eq!(none.outside(), Side::Right);
}

#[test]
fn a_layout_gives_a_road_with_edges_and_corners_with_approaches() {
    let layout = stadium();
    let road = RoadView::from_layout(&layout, 0.0, Side::Left, (0.0, 10.0), 15.0).unwrap();
    assert_eq!(road.stations.len(), layout.samples.len());
    assert_eq!(road.corners.len(), layout.corners.len());
    assert!(road.closed);
    let first = road.stations[0];
    let half = layout.samples[0].half_width;
    let across =
        ((first.left.0 - first.right.0).hypot(first.left.1 - first.right.1) - 2.0 * half).abs();
    assert!(across < 1e-9);
    assert!(road.corners.iter().all(|c| c.approach_m > 0.0));
}

#[test]
fn a_layout_without_samples_gives_no_road() {
    let mut layout = stadium();
    layout.samples.truncate(1);
    assert!(RoadView::from_layout(&layout, 0.0, Side::Left, (0.0, 1.0), 15.0).is_none());
}
