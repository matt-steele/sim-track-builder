//! Unit tests for layout lookup.

use crate::layout::spec::{ElementSpec, StraightSpec, TrackSpec};
use crate::layout::{LayoutSample, Pose, build_layout, offset_point};
use crate::math::Vec3;

/// A 100 m straight along +x, 8 m wide.
fn straight() -> crate::layout::Layout {
    build_layout(&TrackSpec {
        elements: vec![ElementSpec::Straight(StraightSpec {
            width_m: 8.0,
            length_m: Some(100.0),
        })],
        ..TrackSpec::default()
    })
    .unwrap()
}

#[test]
fn reads_between_samples_and_clamps_past_the_ends() {
    let layout = straight();
    assert!((layout.sample_step_m() - 0.25).abs() < 1e-12);
    let mid = layout.track_at(10.1);
    assert!((mid.s - 10.1).abs() < 1e-9 && (mid.pose.x - 10.1).abs() < 1e-9);
    assert_eq!(mid.half_width, 4.0);
    assert_eq!(layout.track_at(-5.0).s, 0.0);
    let end = layout.track_at(500.0);
    assert!((end.s - 100.0).abs() < 1e-9);
    assert_eq!(end.element, 0);
}

#[test]
fn offsets_to_the_left_of_the_heading() {
    let layout = straight();
    let (x, y) = offset_point(&layout.track_at(20.0).pose, 3.0);
    assert!((x - 20.0).abs() < 1e-9 && (y - 3.0).abs() < 1e-9);
}

#[test]
fn finds_the_track_position_of_a_point() {
    let layout = straight();
    let (s, offset) = layout.position_of(30.1, -2.5, None);
    assert!((s - 30.1).abs() < 1e-9 && (offset + 2.5).abs() < 1e-9);
    // Past the end the distance stops at the track's end.
    assert_eq!(layout.position_of(150.0, 0.0, None).0, 100.0);
    // A range keeps the search to its own stretch.
    let (s, _) = layout.position_of(80.0, 0.0, Some((10.0, 20.0)));
    assert!((s - 20.25).abs() < 1e-9);
    // A range past the end still finds a sample.
    assert_eq!(layout.position_of(80.0, 0.0, Some((500.0, 600.0))).0, 99.75);
}

#[test]
fn samples_turn_into_level_world_frames() {
    // A sample heading north (90°) at plan (3, 4) faces world -Z at (3, 0, -4).
    let sample = LayoutSample {
        s: 12.0,
        pose: Pose {
            x: 3.0,
            y: 4.0,
            heading: std::f64::consts::FRAC_PI_2,
        },
        curvature: 0.0,
        half_width: 5.0,
        element: 0,
    };
    let f = sample.frame();
    assert!((f.position - Vec3::new(3.0, 0.0, -4.0)).length() < 1e-12);
    assert!((f.forward - Vec3::new(0.0, 0.0, -1.0)).length() < 1e-12);
    assert_eq!(
        (f.distance, f.half_width_left, f.half_width_right),
        (12.0, 5.0, 5.0)
    );
}

#[test]
fn a_search_near_the_start_wraps_round_a_circuit() {
    // A point 10 m before the stadium's start line, searched round s = 0.
    let track = crate::pit::test_support::stadium();
    let lap = track.length_m;
    let before = track.track_at(lap - 10.0).pose;
    let (s, offset) = track.position_near(before.x, before.y, 0.0, 100.0);
    assert!(
        (s - (lap - 10.0)).abs() < 0.1 && offset.abs() < 0.1,
        "{s} {offset}"
    );
    // Past the lap's end it wraps the other way.
    let after = track.track_at(10.0).pose;
    let (s, _) = track.position_near(after.x, after.y, lap - 5.0, 100.0);
    assert!((s - 10.0).abs() < 0.1);
    // A window inside the lap, or as long as it, is a plain search.
    let mid = track.track_at(200.0).pose;
    assert!((track.position_near(mid.x, mid.y, 200.0, 50.0).0 - 200.0).abs() < 0.1);
    assert!((track.position_near(mid.x, mid.y, 0.0, lap).0 - 200.0).abs() < 0.1);
}

#[test]
fn a_search_near_the_start_of_an_open_layout_clamps() {
    let track = straight();
    let (s, _) = track.position_near(-20.0, 0.0, 0.0, 50.0);
    assert!(s.abs() < 1e-9);
}
