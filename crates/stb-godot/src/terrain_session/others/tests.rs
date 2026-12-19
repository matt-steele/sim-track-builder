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
        limiter: None,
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
fn other_roads_refit_the_ground_with_the_next_road_and_only_when_they_change() {
    // A seam 6 m up beside the road raises the ground near it once the road is set again;
    // setting the same seam again changes nothing.
    let mut s = session();
    let road = crate::terrain_session::tests::frames(0.0);
    let before = s.ground_height(20.0, 30.0).unwrap();
    let chains = seam_chains(&[seam(-30.0, 6.0)]);
    s.set_other_roads(chains.clone());
    assert!(!s.set_road(&road, false).unwrap().is_empty());
    assert!(s.ground_height(20.0, 30.0).unwrap() > before + 1.0);
    s.set_other_roads(chains);
    assert!(s.set_road(&road, false).unwrap().is_empty());
    // Clearing them puts the ground back.
    s.set_other_roads(Vec::new());
    assert!(!s.set_road(&road, false).unwrap().is_empty());
    assert!((s.ground_height(20.0, 30.0).unwrap() - before).abs() < 1e-9);
}

/// An edge from plan (`x0`, 0) to (`x1`, 0) at 1 m.
fn edge(x0: f64, x1: f64) -> Vec<GroundVertex> {
    [x0, x1]
        .into_iter()
        .map(|x| GroundVertex {
            x,
            y: 0.0,
            height_m: 1.0,
        })
        .collect()
}

#[test]
fn connected_edges_join_into_one_polyline_whatever_their_direction() {
    // 0-10, 20-10 (turned round) and 20-30 make one line from 0 to 30; 50-60 stays apart.
    let joined = join_seams(&[
        edge(0.0, 10.0),
        edge(20.0, 10.0),
        edge(20.0, 30.0),
        edge(50.0, 60.0),
    ]);
    assert_eq!(joined.len(), 2);
    let xs: Vec<f64> = joined[0].iter().map(|v| v.x).collect();
    assert_eq!(xs, [0.0, 10.0, 20.0, 30.0]);
    assert_eq!(joined[1].len(), 2);
}

#[test]
fn a_seam_found_mid_line_is_joined_at_both_ends() {
    // Starting from the middle edge, the line grows both ways.
    let joined = join_seams(&[edge(10.0, 20.0), edge(0.0, 10.0), edge(20.0, 30.0)]);
    assert_eq!(joined.len(), 1);
    assert_eq!(joined[0].len(), 4);
}

#[test]
fn a_loop_of_edges_closes_on_its_first_vertex() {
    let joined = join_seams(&[edge(0.0, 10.0), edge(10.0, 20.0), edge(20.0, 0.0)]);
    assert_eq!(joined.len(), 1);
    assert_eq!(key(&joined[0][0]), key(joined[0].last().unwrap()));
    assert_eq!(joined[0].len(), 4);
}

#[test]
fn many_connected_edges_become_one_chain_of_samples() {
    let edges: Vec<_> = (0..50)
        .map(|i| edge(f64::from(i), f64::from(i + 1)))
        .collect();
    let chains = seam_chains(&edges);
    assert_eq!(chains.len(), 1);
    assert_eq!(chains[0].len(), 51);
}

#[test]
fn empty_seams_are_ignored_when_joining() {
    assert!(join_seams(&[Vec::new()]).is_empty());
}
