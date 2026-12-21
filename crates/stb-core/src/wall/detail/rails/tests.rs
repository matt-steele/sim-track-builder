//! Unit tests for the parent module.
use super::super::frame::frames;
use super::*;
use crate::math::Vec3;
use crate::wall::WallSection;

/// Frames of a level wall `length` m long.
fn level(length: i32) -> Vec<Frame> {
    let sections: Vec<WallSection> = (0..=length)
        .map(|i| WallSection {
            near: Vec3::new(f64::from(i), 0.0, 0.0),
            far: Vec3::new(f64::from(i), 0.0, 0.3),
            along_m: f64::from(i),
        })
        .collect();
    frames(&sections, 0.93, &|_| 0.0)
}

#[test]
fn a_rail_is_a_w_across_a_third_of_the_height() {
    let points = front(1, 0.93);
    assert_eq!(points.len(), 5);
    assert!((points[0].1 - 0.31).abs() < 1e-9 && (points[4].1 - 0.62).abs() < 1e-9);
    assert!((points[1].0 - RIB_M).abs() < 1e-9 && points[2].0.abs() < 1e-9);
}

#[test]
fn rail_steel_follows_the_wall_and_the_rib() {
    let (u, v) = steel_uv(3.0, (RIB_M, 0.1));
    assert!((u - 1.0).abs() < 1e-9 && (v - (STEEL_V + STEEL_V_SPAN)).abs() < 1e-9);
}

#[test]
fn three_rails_front_and_back_a_step_and_posts_every_three_metres() {
    let pieces = pieces(&level(7), 0.93);
    // 7 steps x 3 rails x 2 strips, then posts at 0, 3, 6 and the end, 7.
    assert_eq!(pieces.len(), 7 * RAIL_COUNT * 2 + 4);
}

#[test]
fn posts_run_to_the_foot_and_stay_on_the_wall() {
    let posts = posts(&level(3));
    assert_eq!(posts.len(), 2);
    let lowest = posts[0]
        .vertices
        .iter()
        .map(|v| v.position[1])
        .fold(f32::MAX, f32::min);
    assert!(f64::from(lowest) < -0.1);
    assert!(posts[0].vertices.iter().all(|v| v.position[0] >= -1e-6));
}
