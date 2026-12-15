//! Unit tests for the parent module.
use super::*;
use stb_core::math::Vec3;
use stb_core::track::Frame;

/// Frames of a level road 200 m east, 10 m wide, every 10 m.
fn frames() -> Vec<Frame> {
    (0..=20)
        .map(|i| {
            let x = f64::from(i) * 10.0;
            Frame::flat(
                Vec3::new(x, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                x,
                5.0,
                5.0,
            )
        })
        .collect()
}

/// A hill 6 m high and 40 m across at world (`x`, `z`).
fn hill(x: f64, z: f64) -> TerrainPoint {
    TerrainPoint {
        id: "t1".to_owned(),
        x,
        z,
        height_m: 6.0,
        radius_m: 40.0,
    }
}

#[test]
fn terrain_points_shape_the_natural_ground_away_from_the_road() {
    // A hill 120 m south of the road, on a grid node: full height at its top.
    let mut s = TerrainSession::default();
    s.set_road(&frames(), false).unwrap();
    let changed = s.set_land(&[hill(100.0, 120.0)]);
    assert!(!changed.is_empty());
    let shown = s.shown.as_ref().unwrap();
    assert!((shown.sample(100.0, 120.0) - 6.0).abs() < 0.2);
    // The same points again change nothing.
    assert!(s.set_land(&[hill(100.0, 120.0)]).is_empty());
    // Removing them flattens the ground again.
    assert!(!s.set_land(&[]).is_empty());
    assert_eq!(s.shown.as_ref().unwrap().sample(100.0, 120.0), 0.0);
}

#[test]
fn a_new_grid_starts_from_the_points() {
    // Points set before any road are applied when the grid is made.
    let mut s = TerrainSession::default();
    assert!(s.set_land(&[hill(100.0, 120.0)]).is_empty());
    s.set_road(&frames(), false).unwrap();
    assert!((s.shown.as_ref().unwrap().sample(100.0, 120.0) - 6.0).abs() < 0.2);
}
