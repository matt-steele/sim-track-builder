//! Unit tests for the parent module.
use super::*;
use crate::ground::area::{BoundaryPoint, RoadRef, SurfaceKind};
use crate::layout::Station;
use crate::pit::Side;
use crate::pit::test_support::stadium;

/// A valid area with `points` control points on element `e1`.
fn area(points: usize) -> RunoffArea {
    RunoffArea {
        id: "a1".to_owned(),
        name: "Runoff".to_owned(),
        surface: SurfaceKind::Asphalt,
        layer: 0,
        road: RoadRef::Track,
        side: Side::Right,
        start: Station::new("e1", 0.1),
        end: Station::new("e1", 0.5),
        points: (0..points)
            .map(|i| BoundaryPoint {
                at: Station::new("e1", 0.2 + 0.01 * i as f64),
                offset_m: 10.0,
                height_offset_m: 0.0,
            })
            .collect(),
    }
}

#[test]
fn numbers_in_range_pass() {
    assert_eq!(check_numbers(&area(1)), Ok(()));
    assert_eq!(check_numbers(&area(MAX_POINTS)), Ok(()));
}

#[test]
fn point_counts_outside_the_limits_are_refused() {
    assert_eq!(check_numbers(&area(0)), Err(AreaError::PointCount));
    assert_eq!(
        check_numbers(&area(MAX_POINTS + 1)),
        Err(AreaError::PointCount)
    );
}

#[test]
fn bad_numbers_are_refused() {
    // A fraction past 1, an offset too small or not a number, a height too large.
    let mut cases = Vec::new();
    let mut a = area(1);
    a.end.fraction = 1.5;
    cases.push(a);
    for offset in [f64::NAN, MIN_OFFSET_M / 2.0, MAX_OFFSET_M * 2.0] {
        let mut a = area(1);
        a.points[0].offset_m = offset;
        cases.push(a);
    }
    for height in [f64::INFINITY, MAX_HEIGHT_OFFSET_M + 1.0] {
        let mut a = area(1);
        a.points[0].height_offset_m = height;
        cases.push(a);
    }
    for case in cases {
        assert_eq!(check_numbers(&case), Err(AreaError::BadNumber), "{case:?}");
    }
}

#[test]
fn knots_must_be_apart() {
    assert_eq!(check_gaps(&[(0.0, 0.0), (1.0, 0.0)]), Ok(()));
    assert_eq!(
        check_gaps(&[(0.0, 0.0), (0.1, 0.0)]),
        Err(AreaError::PointsTooClose)
    );
    assert!((distance((0.0, 0.0), (3.0, 4.0)) - 5.0).abs() < 1e-12);
}

#[test]
fn a_boundary_on_the_road_is_refused_but_its_anchors_may_touch_it() {
    // The stadium's first straight runs east along y = 0 with a 12 m road.
    let layout = stadium();
    let off_road = [(10.0, 0.0), (20.0, -15.0), (30.0, 0.0)];
    assert_eq!(check_off_road(&off_road, &layout), Ok(()));
    let over = [(10.0, -10.0), (20.0, -2.0), (30.0, -10.0)];
    assert_eq!(check_off_road(&over, &layout), Err(AreaError::CrossesRoad));
    assert_eq!(check_off_road(&[], &layout), Ok(()));
}

#[test]
fn crossing_polygons_are_refused() {
    // A square is simple; a bow tie crosses itself.
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    assert_eq!(check_simple(&square), Ok(()));
    let bow_tie = [(0.0, 0.0), (1.0, 1.0), (1.0, 0.0), (0.0, 1.0)];
    assert_eq!(check_simple(&bow_tie), Err(AreaError::SelfIntersects));
}

#[test]
fn crossing_needs_both_segments_to_be_cut() {
    // An X crosses; a T that only touches does not; a left turn is positive.
    assert!(segments_cross(
        (0.0, 0.0),
        (2.0, 2.0),
        (0.0, 2.0),
        (2.0, 0.0)
    ));
    assert!(!segments_cross(
        (0.0, 0.0),
        (2.0, 0.0),
        (1.0, 0.0),
        (1.0, 1.0)
    ));
    assert!(turn((0.0, 0.0), (1.0, 0.0), (1.0, 1.0)) > 0.0);
}

#[test]
fn every_error_explains_itself() {
    let errors = [
        AreaError::UnknownElement("e9".to_owned()),
        AreaError::BadNumber,
        AreaError::PointCount,
        AreaError::TooShort,
        AreaError::PointsTooClose,
        AreaError::CrossesRoad,
        AreaError::SelfIntersects,
    ];
    for e in errors {
        assert!(!e.to_string().is_empty());
    }
    assert!(
        AreaError::UnknownElement("e9".to_owned())
            .to_string()
            .contains("e9")
    );
}
