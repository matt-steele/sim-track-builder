//! Unit tests for the parent module.
use super::*;
use crate::layout::Station;
use crate::pit::Side;
use crate::pit::test_support::{ROAD_WIDTH_M, STRAIGHT_M, ids, stadium};
use crate::wall::{WallKind, WallPoint, wall_fit};

/// The sections of a `kind` wall on `side` from `start` to `end`, on a road whose
/// edge rises 1 m per 100 m along the lap.
fn sections(kind: WallKind, side: Side, start: Station, end: Station) -> Vec<WallSection> {
    let layout = stadium();
    let wall = Wall::new("w1", kind, side, start, end);
    let span = wall_fit(&wall, &ids(), &layout).unwrap();
    wall_sections(&wall, &span, &layout, &|s| s / 100.0, &|_| 0.0)
}

#[test]
fn a_straight_wall_stands_its_gap_beyond_the_road_edge() {
    // The stadium's first straight runs east (+x) from the origin; left is north (-z).
    let left = sections(
        WallKind::Concrete,
        Side::Left,
        Station::new("e1", 0.0),
        Station::new("e1", 0.5),
    );
    let near_m = ROAD_WIDTH_M / 2.0 + crate::wall::DEFAULT_OFFSET_M;
    let first = left[0];
    assert!((first.near.z + near_m).abs() < 1e-6, "{first:?}");
    assert!((first.far.z + near_m + WallKind::Concrete.thickness_m()).abs() < 1e-6);
    // One section per metre, the last at the wall's end, heights from the road edge.
    assert_eq!(left.len(), (STRAIGHT_M / 2.0) as usize + 1);
    let last = left.last().unwrap();
    assert!((last.near.x - first.near.x - STRAIGHT_M / 2.0).abs() < 1e-6);
    assert!((last.near.y - 2.0).abs() < 1e-9);
    // The texture distance runs along the rising face.
    assert!((last.along_m - (STRAIGHT_M / 2.0).hypot(2.0)).abs() < 1e-6);
    // On the right it mirrors.
    let right = sections(
        WallKind::Concrete,
        Side::Right,
        Station::new("e1", 0.0),
        Station::new("e1", 0.5),
    );
    assert!((right[0].near.z - near_m).abs() < 1e-6);
}

#[test]
fn a_wall_over_the_start_line_wraps_round_the_lap() {
    let layout = stadium();
    let s = sections(
        WallKind::Armco,
        Side::Right,
        Station::new("e4", 0.99),
        Station::new("e1", 0.01),
    );
    // It ends just past the start, at the same plan place as the lap's start + 4 m.
    let end = s.last().unwrap();
    let expected = layout.track_at(STRAIGHT_M * 0.01).pose;
    assert!((end.near.x - expected.x).abs() < 1e-6);
    // Distances stay within the lap, so the edge heights stay small.
    assert!(end.near.y < 5.0);
    // Its texture distance keeps counting across the line.
    assert!(end.along_m > s[0].along_m);
}

#[test]
fn the_outside_face_of_a_turn_is_longer_than_its_centreline() {
    // The hairpins turn left, so the right side is outside them.
    let s = sections(
        WallKind::TyreWall,
        Side::Right,
        Station::new("e2", 0.0),
        Station::new("e2", 1.0),
    );
    let layout = stadium();
    assert!(s.last().unwrap().along_m > layout.element_length_m(1));
}

#[test]
fn a_wall_stands_beyond_a_kerb_that_is_wider_than_its_gap() {
    let layout = stadium();
    let wall = Wall::new(
        "w1",
        WallKind::Concrete,
        Side::Left,
        Station::new("e1", 0.0),
        Station::new("e1", 0.5),
    );
    let span = wall_fit(&wall, &ids(), &layout).unwrap();
    // A 5 m kerb is wider than the 3 m default gap, so the wall stands past it...
    let past = wall_sections(&wall, &span, &layout, &|_| 0.0, &|_| 5.0);
    assert!((past[0].near.z + ROAD_WIDTH_M / 2.0 + 5.0).abs() < 1e-6);
    // ...and a narrow one leaves the gap as set.
    let narrow = wall_sections(&wall, &span, &layout, &|_| 0.0, &|_| 1.0);
    let gap = ROAD_WIDTH_M / 2.0 + crate::wall::DEFAULT_OFFSET_M;
    assert!((narrow[0].near.z + gap).abs() < 1e-6);
}

#[test]
fn curve_points_pull_the_wall_to_their_gap() {
    let layout = stadium();
    let mut wall = Wall::new(
        "w1",
        WallKind::Concrete,
        Side::Left,
        Station::new("e1", 0.0),
        Station::new("e1", 0.5),
    );
    wall.points
        .push(WallPoint::new(Station::new("e1", 0.25), 9.0));
    let fit = wall_fit(&wall, &ids(), &layout).unwrap();
    let sections = wall_sections(&wall, &fit, &layout, &|_| 0.0, &|_| 0.0);
    // The ends keep the wall's own gap; the section nearest the point is 9 m out.
    let out = |s: &WallSection| -s.near.z - ROAD_WIDTH_M / 2.0;
    assert!((out(&sections[0]) - 3.0).abs() < 1e-6);
    let mid = &sections[sections.len() / 2];
    assert!((out(mid) - 9.0).abs() < 0.2);
}
