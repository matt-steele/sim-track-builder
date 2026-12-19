//! Unit tests for the parent module.
use super::*;
use crate::layout::{Station, build_layout};
use crate::pit::Side;
use crate::pit::test_support::{ROAD_WIDTH_M, STRAIGHT_M, ids, stadium, stadium_spec};
use crate::wall::{MAX_OFFSET_M, WallKind, WallPoint};

/// A concrete wall on `side` from `start` to `end`.
fn wall(side: Side, start: Station, end: Station) -> Wall {
    Wall::new("w1", WallKind::Concrete, side, start, end)
}

#[test]
fn a_wall_on_one_straight_covers_its_stretch() {
    let layout = stadium();
    let w = wall(
        Side::Left,
        Station::new("e1", 0.25),
        Station::new("e1", 0.75),
    );
    let span = wall_span(&w, &ids(), &layout).unwrap();
    assert!((span.from_s - STRAIGHT_M * 0.25).abs() < 1e-9);
    assert!((span.length_m() - STRAIGHT_M * 0.5).abs() < 1e-9);
}

#[test]
fn distances_are_even_and_include_both_ends() {
    let span = WallSpan {
        from_s: 10.0,
        to_s: 13.0,
    };
    assert_eq!(span.distances(1.0), vec![10.0, 11.0, 12.0, 13.0]);
    // A step that does not divide the length evenly is shortened.
    let d = span.distances(2.0);
    assert_eq!(d.len(), 3);
    assert_eq!((d[0], d[2]), (10.0, 13.0));
    // A step longer than the wall still gives both ends.
    assert_eq!(span.distances(100.0), vec![10.0, 13.0]);
}

#[test]
fn on_lap_folds_only_circuits() {
    let layout = stadium();
    let lap = layout.length_m;
    assert!((on_lap(lap + 5.0, &layout) - 5.0).abs() < 1e-9);
    assert!((on_lap(-5.0, &layout) - (lap - 5.0)).abs() < 1e-9);
    let mut open = stadium_spec();
    open.closed = false;
    let open = build_layout(&open).unwrap();
    assert_eq!(on_lap(open.length_m + 5.0, &open), open.length_m + 5.0);
}

#[test]
fn a_wall_may_run_over_a_circuits_start_line() {
    let layout = stadium();
    // From the last hairpin's middle to a quarter of the first straight.
    let w = wall(
        Side::Right,
        Station::new("e4", 0.5),
        Station::new("e1", 0.25),
    );
    let span = wall_span(&w, &ids(), &layout).unwrap();
    assert!(span.to_s > layout.length_m);
    assert!(span.to_s - layout.length_m - STRAIGHT_M * 0.25 < 1e-6);
}

#[test]
fn an_open_track_refuses_a_backwards_wall() {
    let mut spec = stadium_spec();
    spec.closed = false;
    let layout = build_layout(&spec).unwrap();
    let w = wall(
        Side::Right,
        Station::new("e3", 0.5),
        Station::new("e1", 0.25),
    );
    assert_eq!(wall_span(&w, &ids(), &layout), Err(WallError::Backwards));
}

#[test]
fn bad_walls_are_refused_with_the_reason() {
    let layout = stadium();
    // Too short.
    let short = wall(
        Side::Left,
        Station::new("e1", 0.5),
        Station::new("e1", 0.5005),
    );
    assert!(matches!(
        wall_span(&short, &ids(), &layout),
        Err(WallError::TooShort(_))
    ));
    // On an element this track does not have.
    let lost = wall(Side::Left, Station::new("e9", 0.0), Station::new("e1", 0.5));
    assert_eq!(
        wall_span(&lost, &ids(), &layout),
        Err(WallError::NoSuchElement("e9".into()))
    );
    // A bad value fails before the layout is looked at.
    let mut tall = wall(Side::Left, Station::new("e1", 0.1), Station::new("e1", 0.5));
    tall.height_m = 50.0;
    assert_eq!(
        wall_span(&tall, &ids(), &layout),
        Err(WallError::BadHeight(50.0))
    );
}

#[test]
fn a_wall_too_far_inside_a_turn_is_refused() {
    let layout = stadium();
    // The hairpins turn left, so the left side is inside them.
    let mut inside = wall(Side::Left, Station::new("e2", 0.1), Station::new("e2", 0.9));
    let radius = 1.0 / layout.track_at(STRAIGHT_M + 10.0).curvature;
    inside.offset_m = (radius - ROAD_WIDTH_M / 2.0).min(MAX_OFFSET_M);
    assert_eq!(
        wall_span(&inside, &ids(), &layout),
        Err(WallError::TooFarInside)
    );
    // The same gap outside the turn is fine.
    let mut outside = inside.clone();
    outside.side = Side::Right;
    assert!(wall_span(&outside, &ids(), &layout).is_ok());
}

#[test]
fn curve_points_must_be_on_the_wall_and_apart() {
    let layout = stadium();
    let mut w = wall(
        Side::Left,
        Station::new("e1", 0.25),
        Station::new("e1", 0.75),
    );
    let with = |w: &Wall, at: f64| {
        let mut w = w.clone();
        w.points.push(WallPoint::new(Station::new("e1", at), 6.0));
        w
    };
    assert!(wall_fit(&with(&w, 0.5), &ids(), &layout).is_ok());
    // Before the start, on the end, and a second point beside the first.
    for at in [0.1, 0.25, 0.75, 0.9] {
        let bad = wall_fit(&with(&w, at), &ids(), &layout);
        assert_eq!(bad.unwrap_err(), WallError::BadPoint, "at {at}");
    }
    w = with(&w, 0.5);
    let close = with(&w, 0.5 + 0.5 / STRAIGHT_M);
    assert_eq!(
        wall_fit(&close, &ids(), &layout).unwrap_err(),
        WallError::BadPoint
    );
    // A point on an element the track lacks.
    let mut off = w.clone();
    off.points[0].station = Station::new("zz", 0.5);
    assert!(wall_fit(&off, &ids(), &layout).is_err());
}

#[test]
fn a_fit_reports_the_gap_along_the_wall() {
    let layout = stadium();
    let mut w = wall(Side::Left, Station::new("e1", 0.0), Station::new("e1", 1.0));
    w.points.push(WallPoint::new(Station::new("e1", 0.5), 8.0));
    let fit = wall_fit(&w, &ids(), &layout).unwrap();
    assert!((fit.gap_at(STRAIGHT_M / 2.0) - 8.0).abs() < 1e-6);
    assert!((fit.gap_at(0.0) - w.offset_m).abs() < 1e-9);
}

#[test]
fn a_point_too_far_out_inside_a_turn_is_refused() {
    let layout = stadium();
    let mut w = wall(Side::Left, Station::new("e2", 0.0), Station::new("e2", 1.0));
    w.points
        .push(WallPoint::new(Station::new("e2", 0.5), MAX_OFFSET_M));
    assert_eq!(
        wall_fit(&w, &ids(), &layout).unwrap_err(),
        WallError::TooFarInside
    );
}

#[test]
fn a_short_wall_without_points_still_fits() {
    let layout = stadium();
    let w = wall(
        Side::Left,
        Station::new("e1", 0.0),
        Station::new("e1", 1.2 / STRAIGHT_M),
    );
    assert!(wall_fit(&w, &ids(), &layout).is_ok());
}
