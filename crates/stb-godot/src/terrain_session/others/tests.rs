//! Unit tests for the parent module.
use super::*;
use crate::terrain_session::tests::session;
use stb_core::track::{Centreline, Frame};

/// A pit lane of `n` frames along +X at z = `z`, 6 m wide, with `decks` marking bridge frames.
fn scene(n: usize, z: f64, decks: Vec<bool>) -> PitScene {
    let frames: Vec<Frame> = (0..n)
        .map(|i| {
            let along = i as f64 * 10.0;
            Frame::flat(
                Vec3::new(along, 4.0, z),
                Vec3::new(1.0, 0.0, 0.0),
                along,
                3.0,
                3.0,
            )
        })
        .collect();
    PitScene {
        lane: Centreline::new(frames, n as f64 * 10.0).unwrap(),
        boxes: Vec::new(),
        paint: stb_core::pit::PitPaint::default(),
        decks,
        structure: Vec::new(),
    }
}

/// A seam from plan (0, `y`) to (40, `y`) at `height_m`.
fn seam(y: f64, height_m: f64) -> Vec<GroundVertex> {
    [0.0, 40.0]
        .into_iter()
        .map(|x| GroundVertex { x, y, height_m })
        .collect()
}

#[test]
fn a_lane_without_decks_is_one_chain_of_road_samples() {
    let chains = pit_chains(&scene(4, 30.0, Vec::new()));
    assert_eq!(chains.len(), 1);
    assert_eq!(chains[0].len(), 4);
    assert!((chains[0][1].half_width_m - 3.0).abs() < 1e-9);
}

#[test]
fn deck_frames_split_the_lane_and_short_runs_are_dropped() {
    // Frames 0-2 on the ground, 3 a deck, 4 alone on the ground (too short), 5 a deck.
    let decks = vec![false, false, false, true, false, true];
    let chains = pit_chains(&scene(6, 30.0, decks));
    assert_eq!(chains.len(), 1);
    assert_eq!(chains[0].len(), 3);
}

#[test]
fn seams_become_zero_width_chains_in_world_space() {
    // Plan north is world -z; the height carries over; a one-vertex seam is dropped.
    let chains = seam_chains(&[seam(25.0, 2.5), seam(0.0, 1.0)[..1].to_vec()]);
    assert_eq!(chains.len(), 1);
    assert_eq!(chains[0][1].position, Vec3::new(40.0, 2.5, -25.0));
    assert!(chains[0][0].half_width_m.abs() < 1e-12);
}

#[test]
fn other_roads_refit_the_ground_once_and_only_when_they_change() {
    // A seam 6 m up beside the road raises the ground near it; setting it again does nothing.
    let mut s = session();
    let before = s.ground_height(20.0, 30.0).unwrap();
    let chains = seam_chains(&[seam(-30.0, 6.0)]);
    let changed = s.set_other_roads(chains.clone());
    assert!(!changed.is_empty());
    assert!(s.ground_height(20.0, 30.0).unwrap() > before + 1.0);
    assert!(s.set_other_roads(chains).is_empty());
    // Clearing them puts the ground back.
    assert!(!s.set_other_roads(Vec::new()).is_empty());
    assert!((s.ground_height(20.0, 30.0).unwrap() - before).abs() < 1e-9);
}
