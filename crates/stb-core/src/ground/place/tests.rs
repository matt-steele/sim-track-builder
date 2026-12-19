//! Unit tests for the parent module.
use super::*;
use crate::ground::{BoundaryPoint, RoadRef, SurfaceKind};
use crate::kerb::KerbBands;
use crate::layout::{Station, station_s};
use crate::pit::test_support::{ROAD_WIDTH_M, STRAIGHT_M, ids, stadium};
use crate::surface::{FlatSurface, LapRange, Section, SurfaceEdit};

/// A road whose left edge is 1.2 m up and right edge level: a bank of 0.1 per metre.
struct Banked;

impl RoadSurface for Banked {
    fn section(&self, _s: f64) -> Section {
        Section {
            left_m: 1.2,
            right_m: 0.0,
        }
    }
    fn section_slope(&self, _s: f64) -> Section {
        Section::default()
    }
    fn dirty_range(&self, _edit: SurfaceEdit) -> LapRange {
        LapRange::Whole
    }
}

/// An area on the left of the first straight with one point 10 m out, 0.5 m raised.
fn runoff() -> RunoffArea {
    RunoffArea {
        id: "a1".to_owned(),
        name: "Runoff".to_owned(),
        surface: SurfaceKind::Asphalt,
        layer: 1,
        road: RoadRef::Track,
        side: Side::Left,
        start: Station::new("e1", 0.25),
        end: Station::new("e1", 0.75),
        points: vec![BoundaryPoint {
            at: Station::new("e1", 0.5),
            offset_m: 10.0,
            height_offset_m: 0.5,
        }],
    }
}

#[test]
fn knots_run_from_anchor_through_points_to_anchor() {
    let layout = stadium();
    let k = knots(
        &runoff(),
        &ids(),
        &layout,
        &FlatSurface,
        &KerbBands::default(),
    )
    .unwrap();
    assert_eq!(k.len(), 3);
    let half = ROAD_WIDTH_M / 2.0;
    // The first straight runs east along y = 0; left is north.
    assert!((k[0].0 - 100.0).abs() < 1e-6 && (k[0].1 - half).abs() < 1e-6);
    assert!((k[1].0 - 200.0).abs() < 1e-6 && (k[1].1 - half - 10.0).abs() < 1e-6);
    assert!((k[2].0 - 300.0).abs() < 1e-6);
    let mut gone = runoff();
    gone.end.element = "e9".to_owned();
    assert!(knots(&gone, &ids(), &layout, &FlatSurface, &KerbBands::default()).is_err());
}

#[test]
fn point_info_carries_the_bank_outward_and_adds_the_offset() {
    let layout = stadium();
    let info = point_info(&runoff(), 0, &ids(), &layout, &Banked).unwrap();
    assert!((info.s - STRAIGHT_M / 2.0).abs() < 1e-9);
    assert!((info.out_m - 10.0).abs() < 1e-12);
    assert!((info.edge_height_m - 1.2).abs() < 1e-12);
    assert!((info.bank_deg - 0.1_f64.atan().to_degrees()).abs() < 1e-9);
    assert!((info.default_height_m - 2.2).abs() < 1e-9);
    assert!((info.height_m - 2.7).abs() < 1e-9);
    // On the right the bank falls away from the road.
    let (height, slope) = edge_height(&layout, &Banked, Side::Right, 50.0);
    assert!(height.abs() < 1e-12 && (slope + 0.1).abs() < 1e-12);
    assert_eq!(
        point_info(&runoff(), 1, &ids(), &layout, &Banked),
        Err(AreaError::PointCount)
    );
    let mut gone = runoff();
    gone.points[0].at.element = "e9".to_owned();
    assert!(point_info(&gone, 0, &ids(), &layout, &Banked).is_err());
}

#[test]
fn locate_measures_out_from_the_chosen_edge() {
    let layout = stadium();
    let half = ROAD_WIDTH_M / 2.0;
    let place = locate(&layout, Side::Left, (150.0, half + 7.0), None);
    assert!((place.s - 150.0).abs() < 1e-6 && (place.out_m - 7.0).abs() < 1e-6);
    // Over the road, the offset from the left edge is negative.
    let over = locate(&layout, Side::Left, (150.0, -2.0), Some(150.0));
    assert!((over.out_m + half + 2.0).abs() < 1e-6);
    let (side, place) = locate_side(&layout, (150.0, -half - 4.0));
    assert_eq!(side, Side::Right);
    assert!((place.out_m - 4.0).abs() < 1e-6);
    assert_eq!(locate_side(&layout, (150.0, half + 1.0)).0, Side::Left);
}

#[test]
fn a_search_near_the_start_line_looks_both_ways_round() {
    // Just before the line, searching from just after it, finds the end of the lap.
    let layout = stadium();
    let lap = layout.length_m;
    let end = station_s(&Station::new("e4", 0.99), &ids(), &layout).unwrap();
    let at = layout.track_at(end).pose;
    let place = locate(&layout, Side::Left, (at.x, at.y), Some(5.0));
    assert!((place.s - end).abs() < 0.5, "found {} of {lap}", place.s);
    // And the other way: just after the line, searching from the lap's end.
    let place = locate(&layout, Side::Left, (5.0, 0.0), Some(lap - 5.0));
    assert!((place.s - 5.0).abs() < 0.5);
    assert_eq!(windows(&layout, Some(200.0)), vec![(100.0, 300.0)]);
    assert_eq!(windows(&layout, None), vec![(0.0, lap)]);
}

/// A 1.5 m kerb on the left of the first straight, from 50 m to 350 m along it, on
/// the stadium's lap.
fn left_kerb() -> KerbBands {
    let layout = stadium();
    KerbBands {
        spans: vec![crate::kerb::KerbSpan {
            side: Side::Left,
            start_s: 50.0,
            length_m: 300.0,
            width_m: 1.5,
            height_m: 0.05,
            shape: crate::kerb::KerbProfile::Rounded.shape(),
        }],
        lap_m: layout.length_m,
        closed: layout.closed,
    }
}

#[test]
fn knots_and_locate_are_measured_past_the_kerbs() {
    let layout = stadium();
    let kerbs = left_kerb();
    let half = ROAD_WIDTH_M / 2.0;
    // The anchor sits on the kerb's outer edge; the point 10 m out, beyond the kerb's
    // reach, sits 10 m from the road edge.
    let k = knots(&runoff(), &ids(), &layout, &FlatSurface, &kerbs).unwrap();
    assert!((k[0].1 - half - 1.5).abs() < 1e-6);
    assert!((k[1].1 - half - 10.0).abs() < 1e-6);
    // The reverse: 8.5 m from the road edge is 8.5 m out, past the kerb's reach.
    let place = locate_past_kerbs(&layout, &kerbs, Side::Left, (150.0, half + 8.5), None);
    assert!((place.s - 150.0).abs() < 1e-6 && (place.out_m - 8.5).abs() < 1e-6);
    // Close to the road the kerb's width still counts: on its edge is 0 m out.
    let beside = locate_past_kerbs(&layout, &kerbs, Side::Left, (150.0, half + 1.5), None);
    assert!(beside.out_m.abs() < 1e-6);
    // The right edge has no kerb: measured from the road edge.
    let right = locate_past_kerbs(&layout, &kerbs, Side::Right, (150.0, -half - 3.0), None);
    assert!((right.out_m - 3.0).abs() < 1e-6);
}
