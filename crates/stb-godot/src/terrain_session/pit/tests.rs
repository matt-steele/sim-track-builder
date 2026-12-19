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
        paint: stb_core::pit::PitPaint::default(),
        decks: Vec::new(),
        structure: Vec::new(),
        limiter: None,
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

#[test]
fn pit_paint_is_drawn_per_colour_and_lifted_with_the_lane() {
    use stb_core::pit::{Paint, PitPaint};
    // No lane, no paint.
    let mut s = TerrainSession::default();
    assert!(s.pit_paint_arrays().is_empty());
    // One yellow and one white quad, each lying at height 1 m.
    let quad = |x: f64| {
        [
            Vec3::new(x, 1.0, 0.0),
            Vec3::new(x + 1.0, 1.0, 0.0),
            Vec3::new(x + 1.0, 1.0, 1.0),
            Vec3::new(x, 1.0, 1.0),
        ]
    };
    let mut lane = scene();
    lane.paint = PitPaint {
        yellow: vec![quad(0.0)],
        white: vec![quad(4.0)],
    };
    s.set_pit(Some(lane));
    let paint = s.pit_paint_arrays();
    let colours: Vec<Paint> = paint.iter().map(|p| p.paint).collect();
    assert_eq!(colours, [Paint::Yellow, Paint::White]);
    for p in &paint {
        assert_eq!(p.arrays.indices.len(), 6);
        assert!(
            p.arrays
                .positions
                .iter()
                .all(|v| (f64::from(v[1]) - 1.0 - PIT_PREVIEW_RAISE_M).abs() < 1e-6)
        );
    }
}

#[test]
fn the_edge_line_is_drawn_along_the_road_in_white_unless_it_is_off() {
    // An open road of three rows has two gaps, a quad on each side of each.
    let mut s = TerrainSession::default();
    s.set_road(scene().lane.frames(), false).unwrap();
    let paint = s.pit_paint_arrays();
    assert!(!paint.is_empty());
    assert!(paint.iter().all(|p| p.paint == Paint::White));
    // Four quads of four vertices, one mesh.
    let vertices: usize = paint.iter().map(|p| p.arrays.positions.len()).sum();
    assert_eq!(vertices, 4 * 4);
    // Raised a little over the road, like the pit lane's own paint.
    assert!(paint[0].arrays.positions.iter().all(|p| p[1] > 0.0));
    s.set_edge_lines(false);
    assert!(s.pit_paint_arrays().is_empty());
    s.set_edge_lines(true);
    assert!(!s.pit_paint_arrays().is_empty());
}
