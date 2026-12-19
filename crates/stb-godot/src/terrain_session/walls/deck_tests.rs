//! Unit tests for structures standing on a deck or the pit road in the preview (T-253).
use super::*;
use stb_core::scenery::{STRUCTURE_SINK_M, StructureKind};
use stb_core::track::{Centreline, Frame};

/// Height of the test pit road over the ground, metres.
const DECK_M: f64 = 8.0;
/// Where the pit road runs, metres south of the main road.
const LANE_Z: f64 = 30.0;

/// A session with a level road along X at 0 m and a pit road 8 m up, 30 m south.
fn session_with_raised_pit(structures: Vec<Structure>) -> TerrainSession {
    let frames = |y: f64, z: f64, half: f64| -> Vec<Frame> {
        (0..=20)
            .map(|i| {
                let x = f64::from(i) * 10.0;
                Frame::flat(Vec3::new(x, y, z), Vec3::new(1.0, 0.0, 0.0), x, half, half)
            })
            .collect()
    };
    let mut s = TerrainSession::default();
    s.set_road(&frames(0.0, 0.0, 5.0), false).unwrap();
    s.set_structures(structures);
    s.set_pit(Some(stb_core::scene::PitScene {
        lane: Centreline::new(frames(DECK_M, LANE_Z, 3.0), 210.0).unwrap(),
        boxes: Vec::new(),
        paint: stb_core::pit::PitPaint::default(),
        decks: Vec::new(),
        structure: Vec::new(),
        limiter: None,
    }));
    s
}

/// A building at the middle of the pit road, standing on the road if `on_road`.
fn building(on_road: bool) -> Structure {
    let mut b = Structure::new("s1", StructureKind::Building, 100.0, LANE_Z);
    (b.width_m, b.depth_m, b.on_road) = (4.0, 2.0, on_road);
    b
}

/// The lowest height of the one mesh the session draws.
fn base_of(s: &TerrainSession) -> f64 {
    let walls = s.wall_arrays();
    assert_eq!(walls.len(), 1);
    let low = walls[0]
        .arrays
        .positions
        .iter()
        .fold(f32::MAX, |lo, p| lo.min(p[1]));
    f64::from(low)
}

#[test]
fn a_structure_on_the_road_stands_on_the_raised_pit_road() {
    let s = session_with_raised_pit(vec![building(true)]);
    assert!((base_of(&s) - (DECK_M - STRUCTURE_SINK_M)).abs() < 0.05);
}

#[test]
fn a_structure_not_on_the_road_keeps_to_the_ground_beneath_it() {
    let s = session_with_raised_pit(vec![building(false)]);
    assert!(base_of(&s) < DECK_M - 2.0);
}

#[test]
fn a_structure_on_the_road_over_bare_ground_stands_on_the_ground() {
    // Off the pit road and the main road, the only surface is the shown ground.
    let mut b = building(true);
    b.z = 100.0;
    let s = session_with_raised_pit(vec![b]);
    assert!(base_of(&s) < 1.0);
}
