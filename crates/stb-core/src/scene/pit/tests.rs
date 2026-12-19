//! Unit tests for the parent module.
use super::*;
use crate::math::Vec3;

/// A level frame at world (`x`, 0, 0), heading east, 5 m each side.
fn frame(x: f64) -> Frame {
    Frame::flat(
        Vec3::new(x, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        x,
        5.0,
        5.0,
    )
}

/// A straight lane of 11 frames, the middle three on a bridge deck.
fn bridged_lane() -> PitScene {
    let frames = (0..=10).map(|i| frame(f64::from(i) * 10.0)).collect();
    let mut decks = vec![false; 11];
    decks[4..=6].fill(true);
    PitScene {
        lane: Centreline::new(frames, 101.0).unwrap(),
        boxes: Vec::new(),
        paint: PitPaint::default(),
        decks,
        structure: Vec::new(),
        limiter: None,
    }
}

#[test]
fn the_ground_has_a_ring_and_a_seam_for_each_stretch_off_the_deck() {
    let scene = bridged_lane();
    // Two stretches on the ground, either side of the deck.
    assert_eq!(scene.ground_rings().len(), 2);
    assert_eq!(scene.ground_seams().len(), 2);
}

#[test]
fn a_lane_with_no_deck_is_one_ring() {
    let mut scene = bridged_lane();
    scene.decks.clear();
    assert_eq!(scene.ground_rings().len(), 1);
}

#[test]
fn no_pit_lane_has_no_rings() {
    assert!(PitScene::rings_of(None).is_empty());
    let scene = bridged_lane();
    assert_eq!(PitScene::rings_of(Some(&scene)), scene.ground_rings());
}

#[test]
fn a_lane_without_a_limiter_is_all_pit_road() {
    let scene = bridged_lane();
    let stretches = scene.stretches();
    // Only the pit stretch has two or more frames; the empty road cuts are dropped.
    let pits = stretches.iter().filter(|s| s.0 == Surface::Pit).count();
    assert_eq!(pits, 1);
    assert_eq!(
        stretches
            .iter()
            .find(|s| s.0 == Surface::Pit)
            .unwrap()
            .1
            .len(),
        11
    );
}

#[test]
fn road_runs_either_side_of_the_limiters_zone_and_shares_its_frames() {
    let mut scene = bridged_lane();
    scene.limiter = Some((3, 7));
    let stretches = scene.stretches();
    let kinds: Vec<Surface> = stretches.iter().map(|s| s.0).collect();
    assert_eq!(kinds, [Surface::Road, Surface::Pit, Surface::Road]);
    // Frames 0..=3, 3..=7 and 7..=10: neighbours share one, so there is no gap.
    let counts: Vec<usize> = stretches.iter().map(|s| s.1.len()).collect();
    assert_eq!(counts, [4, 5, 4]);
    // Each stretch counts from its own start and says where that was on the lane.
    assert!(stretches.iter().all(|s| s.1.frames()[0].distance == 0.0));
    let starts: Vec<f64> = stretches.iter().map(|s| s.2).collect();
    assert_eq!(starts, [0.0, 30.0, 70.0]);
}

#[test]
fn a_zone_at_the_lanes_end_leaves_no_road_after_it() {
    let mut scene = bridged_lane();
    scene.limiter = Some((2, 99));
    let kinds: Vec<Surface> = scene.stretches().iter().map(|s| s.0).collect();
    assert_eq!(kinds, [Surface::Road, Surface::Pit]);
}
