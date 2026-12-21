//! Unit tests for the parent module.
use super::*;
use crate::wall::WallSection;

/// Sections of a wall along +x for `length` m, road face at z = 0, far face at z = 0.5, on the level.
fn straight(length: usize) -> Vec<WallSection> {
    (0..=length)
        .map(|i| WallSection {
            near: Vec3::new(i as f64, 0.0, 0.0),
            far: Vec3::new(i as f64, 0.0, 0.5),
            along_m: i as f64,
        })
        .collect()
}

#[test]
fn frames_stand_on_the_lower_ground_and_reach_the_higher_plus_height() {
    let ground = |p: Vec3| if p.z > 0.25 { 1.0 } else { 0.0 };
    let f = frames(&straight(2), 2.0, &ground);
    assert_eq!(f.len(), 3);
    assert!((f[0].top.y - 3.0).abs() < 1e-9);
    assert!((f[0].foot_y + WALL_SINK_M).abs() < 1e-9);
    assert!((f[0].width_m - 0.5).abs() < 1e-9);
    assert!((f[0].across.z - 1.0).abs() < 1e-9);
}

#[test]
fn at_finds_a_point_across_and_down_and_the_foot_for_infinity() {
    let f = frames(&straight(1), 1.0, &|_| 0.0);
    let p = f[1].at(0.2, 0.25);
    assert!((p.x - 1.0).abs() < 1e-9 && (p.y - 0.75).abs() < 1e-9 && (p.z - 0.2).abs() < 1e-9);
    assert!((f[1].at(0.0, f64::INFINITY).y + WALL_SINK_M).abs() < 1e-9);
}

#[test]
fn lerp_goes_between_frames() {
    let f = frames(&straight(2), 1.0, &|_| 0.0);
    let mid = f[0].lerp(&f[1], 0.5);
    assert!((mid.top.x - 0.5).abs() < 1e-9 && (mid.along_m - 0.5).abs() < 1e-9);
    assert!((mid.across.length() - 1.0).abs() < 1e-9);
}

#[test]
fn length_is_the_last_distance_and_zero_with_none() {
    assert!((length_m(&frames(&straight(4), 1.0, &|_| 0.0)) - 4.0).abs() < 1e-9);
    assert!(length_m(&[]).abs() < 1e-9);
}

#[test]
fn frame_at_interpolates_clamps_and_gives_the_run() {
    let f = frames(&straight(4), 1.0, &|_| 0.0);
    let (mid, run) = frame_at(&f, 2.5);
    assert!((mid.top.x - 2.5).abs() < 1e-9 && (run.x - 1.0).abs() < 1e-9);
    assert!((frame_at(&f, -3.0).0.top.x).abs() < 1e-9);
    assert!((frame_at(&f, 99.0).0.top.x - 4.0).abs() < 1e-9);
}
