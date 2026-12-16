//! Unit tests for the parent module.
use super::*;
use crate::math::Vec3;
use crate::surface::CrossProfile;

/// A 101 x 41 grid at 1 m spacing from (-50, -20).
fn grid() -> GridSpec {
    GridSpec {
        origin_x: -50.0,
        origin_z: -20.0,
        spacing_m: 1.0,
        cols: 101,
        rows: 41,
    }
}

/// A road sample at plan (`x`, `z`), 4 m wide.
fn sample(x: f64, z: f64) -> RoadSample {
    RoadSample {
        position: Vec3::new(x, 0.0, z),
        half_width_m: 2.0,
        cross_slope: 0.0,
        profile: CrossProfile::FLAT,
    }
}

#[test]
fn node_box_rounds_inwards_and_clamps() {
    // Nodes inside (-2.5, -1.5)..(3.5, 2.2): columns 48..=53, rows 19..=22.
    let spec = grid();
    let (c, r) = node_box(&spec, [-2.5, -1.5], [3.5, 2.2]).unwrap();
    assert_eq!((c, r), (48..=53, 19..=22));
    // A box hanging over the edge is clamped; a box beside the grid is None.
    let (c, _) = node_box(&spec, [-80.0, 0.0], [-49.0, 1.0]).unwrap();
    assert_eq!(c, 0..=1);
    assert_eq!(node_box(&spec, [-80.0, 0.0], [-60.0, 1.0]), None);
}

#[test]
fn segments_are_listed_only_in_the_blocks_they_can_reach() {
    // Two short segments along X at z = 0, reaching 5 m; a third far off the grid.
    let samples = [sample(-40.0, 0.0), sample(-30.0, 0.0), sample(-20.0, 0.0)];
    let index = SegmentIndex::new(&grid(), &samples, |_, _| 5.0);
    assert_eq!((index.reach(0), index.reach(1)), (5.0, 5.0));
    // Node (x = -35, z = 0) is column 15, row 20: both segments' boxes touch its block.
    assert_eq!(index.near(15, 20), &[0, 1]);
    // Far east and far north nothing reaches.
    assert!(index.near(100, 20).is_empty());
    assert!(index.near(15, 0).is_empty());
    let off = [sample(500.0, 500.0), sample(510.0, 500.0)];
    let none = SegmentIndex::new(&grid(), &off, |_, _| 5.0);
    assert!((0..41).all(|row| (0..101).all(|col| none.near(col, row).is_empty())));
}
