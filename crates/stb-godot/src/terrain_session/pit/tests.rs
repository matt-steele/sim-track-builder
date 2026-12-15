//! Unit tests for the parent module.
use super::*;
use stb_core::math::Vec3;
use stb_core::track::{Centreline, Frame};

/// A straight 3-frame pit lane along +X, 6 m wide, resting at height 0.
fn scene() -> PitScene {
    let frames: Vec<Frame> = (0..3)
        .map(|i| {
            let along = f64::from(i) * 10.0;
            Frame::flat(
                Vec3::new(along, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                along,
                3.0,
                3.0,
            )
        })
        .collect();
    PitScene {
        lane: Centreline::new(frames, 25.0).unwrap(),
        boxes: Vec::new(),
    }
}

#[test]
fn no_pit_lane_draws_nothing() {
    // A fresh session has no lane; setting then clearing one draws none either.
    let mut s = TerrainSession::default();
    assert!(s.pit_arrays().is_none());
    s.set_pit(Some(scene()));
    s.set_pit(None);
    assert!(s.pit_arrays().is_none());
}

#[test]
fn a_pit_lane_is_drawn_as_an_open_raised_strip() {
    let mut s = TerrainSession::default();
    s.set_pit(Some(scene()));
    let arrays = s.pit_arrays().unwrap();
    // Three rows of vertices; an open lane joins two row pairs, never the last to the first.
    assert!(arrays.positions.len() >= 6);
    let strips = arrays.positions.len() / 3 - 1;
    assert_eq!(arrays.indices.len(), 2 * strips * 6);
    // Every vertex sits the preview raise above the lane's height.
    assert!(
        arrays
            .positions
            .iter()
            .all(|p| (f64::from(p[1]) - PIT_PREVIEW_RAISE_M).abs() < 1e-6)
    );
}
