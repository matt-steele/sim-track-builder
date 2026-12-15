//! Unit tests for layout lookup.

use crate::layout::spec::{ElementSpec, StraightSpec, TrackSpec};
use crate::layout::{build_layout, offset_point};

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
