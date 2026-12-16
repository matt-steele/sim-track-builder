//! Unit tests for the parent module.
use super::*;
use stb_core::track::Frame;

/// A session on a level road 200 m east at 3 m up, 10 m wide.
fn session() -> TerrainSession {
    let frames: Vec<Frame> = (0..=20)
        .map(|i| {
            let x = f64::from(i) * 10.0;
            Frame::flat(
                Vec3::new(x, 3.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                x,
                5.0,
                5.0,
            )
        })
        .collect();
    let mut s = TerrainSession::default();
    s.set_road(&frames, false).unwrap();
    s
}

#[test]
fn a_ray_down_finds_the_ground_and_moves_nothing() {
    let s = session();
    let down = Ray {
        origin: Vec3::new(100.0, 50.0, 0.0),
        dir: Vec3::new(0.0, -1.0, 0.0),
    };
    let hit = s.ground_hit(&down).unwrap();
    assert!((hit.x - 100.0).abs() < 1e-6 && (hit.y - (3.0 - PREVIEW_SINK)).abs() < 0.01);
    assert!(s.handle_position().is_none());
    let up = Ray {
        dir: Vec3::new(0.0, 1.0, 0.0),
        ..down
    };
    assert!(s.ground_hit(&up).is_none());
    assert!(TerrainSession::default().ground_hit(&down).is_none());
}

/// How far the preview's ground sits under the road.
const PREVIEW_SINK: f64 = super::super::PREVIEW_SINK_M;

#[test]
fn ground_height_is_known_on_the_grid_only() {
    let s = session();
    let on_road = s.ground_height(100.0, 0.0).unwrap();
    assert!((on_road - (3.0 - PREVIEW_SINK)).abs() < 0.01);
    assert!(s.ground_height(1e6, 0.0).is_none());
    assert!(TerrainSession::default().ground_height(0.0, 0.0).is_none());
}
