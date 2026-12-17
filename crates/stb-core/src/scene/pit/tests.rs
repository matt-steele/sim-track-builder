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
