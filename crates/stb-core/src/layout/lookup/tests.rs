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
        trim_left: 0.0,
        trim_right: 0.0,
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
fn a_windowed_search_stays_on_its_own_stretch() {
    let layout = straight();
    // The point beside s = 80 m is out of reach of a 10 m window round 20 m, so the
    // answer is the window's far end, not the point's own place.
    let (s, _) = layout.position_near(80.0, 0.0, 20.0, 10.0);
    assert!((s - 30.25).abs() < 1e-9, "{s}");
    // A point inside the window is found where it is.
    let (s, offset) = layout.position_near(24.0, -1.0, 20.0, 10.0);
    assert!((s - 24.0).abs() < 1e-9 && (offset + 1.0).abs() < 1e-9);
}

#[test]
fn a_circuits_window_wraps_over_the_start_line() {
    let layout = crate::layout::build_layout(&crate::pit::test_support::stadium_spec()).unwrap();
    let length = layout.length_m;
    // A point 3 m before the lap's end is within a 10 m window round s = 2 m.
    let before = layout.track_at(length - 3.0).pose;
    let (s, _) = layout.position_near(before.x, before.y, 2.0, 10.0);
    assert!((s - (length - 3.0)).abs() < 0.5, "{s}");
    // And a window round the lap's end reaches a point just after the start.
    let after = layout.track_at(3.0).pose;
    let (s, _) = layout.position_near(after.x, after.y, length - 2.0, 10.0);
    assert!((s - 3.0).abs() < 0.5, "{s}");
}

#[test]
fn a_windowed_search_does_not_jump_to_a_nearby_road_that_is_far_along_the_lap() {
    let layout = crate::layout::build_layout(&crate::pit::test_support::stadium_spec()).unwrap();
    // A point on the road half a lap away, searched from s = 10 m with a 50 m window.
    let far = layout.track_at(layout.length_m / 2.0).pose;
    let (s, _) = layout.position_near(far.x, far.y, 10.0, 50.0);
    assert!((s - 10.0).abs() <= 50.0 + 1.0, "{s}");
}
