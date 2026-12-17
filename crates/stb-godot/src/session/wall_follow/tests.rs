//! Unit tests for the parent module.
use super::FOLLOW_STEP_M;
use crate::session::tests::stadium;
use crate::session::wall_edit::DRAG_REACH_M;
use crate::session::wall_edit::tests::road_point;

/// The distance between two map points, metres.
fn gap(a: [f32; 2], b: [f32; 2]) -> f64 {
    f64::from(a[0] - b[0]).hypot(f64::from(a[1] - b[1]))
}

#[test]
fn the_followed_stretch_surrounds_the_end() {
    let mut s = stadium();
    let (from, to) = (road_point(&s, 50.0, -1.0), road_point(&s, 150.0, -1.0));
    let id = s.add_wall_between("concrete", from, to, false).unwrap();
    let follow = s.wall_follow(&format!("{id}/end")).unwrap();
    // The anchor is the end's place on the centreline, 150 m along the lap.
    let expected = road_point(&s, 150.0, 0.0).map(|v| v as f32);
    assert!(gap(follow.anchor, expected) < 1.0, "{:?}", follow.anchor);
    // The stretch spans the reach either side, in steps no longer than the step.
    let length: f64 = follow.stretch.windows(2).map(|p| gap(p[0], p[1])).sum();
    assert!((length - 2.0 * DRAG_REACH_M).abs() < 5.0, "{length}");
    assert!(
        follow
            .stretch
            .windows(2)
            .all(|p| gap(p[0], p[1]) <= FOLLOW_STEP_M + 0.1)
    );
    // The start end follows its own place.
    let start = s.wall_follow(&format!("{id}/start")).unwrap();
    assert!(gap(start.anchor, road_point(&s, 50.0, 0.0).map(|v| v as f32)) < 1.0);
}

#[test]
fn a_stretch_over_the_start_line_wraps_and_an_open_road_is_held() {
    let mut s = stadium();
    let (from, to) = (road_point(&s, 20.0, -1.0), road_point(&s, 80.0, -1.0));
    let id = s.add_wall_between("concrete", from, to, false).unwrap();
    // On a circuit the window runs back over the start line, so it keeps its full length.
    let follow = s.wall_follow(&format!("{id}/start")).unwrap();
    let length: f64 = follow.stretch.windows(2).map(|p| gap(p[0], p[1])).sum();
    assert!((length - 2.0 * DRAG_REACH_M).abs() < 15.0, "{length}");
    // An open road's window stops at the road's start.
    let mut open = crate::session::Session::default();
    let (from, to) = (road_point(&open, 20.0, -1.0), road_point(&open, 80.0, -1.0));
    let id = open.add_wall_between("concrete", from, to, false).unwrap();
    let follow = open.wall_follow(&format!("{id}/start")).unwrap();
    let length: f64 = follow.stretch.windows(2).map(|p| gap(p[0], p[1])).sum();
    assert!(length < 2.0 * DRAG_REACH_M - 100.0, "{length}");
}

#[test]
fn unknown_handles_follow_nothing() {
    let s = stadium();
    assert!(s.wall_follow("w1").is_none());
    assert!(s.wall_follow("w1/middle").is_none());
    assert!(s.wall_follow("w99/start").is_none());
}
