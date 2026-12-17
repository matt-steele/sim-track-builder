//! Unit tests for Time Attack checkpoint placement.

use super::*;
use crate::math::Vec3;
use crate::scene::RoadEnds;
use crate::track::{CentrelineSource, Frame, OvalSpec};

/// An open straight road along +X, `length` metres, 10 m wide.
fn road(length: usize) -> Centreline {
    let frames = (0..=length)
        .map(|x| {
            let at = x as f64;
            Frame::flat(
                Vec3::new(at, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                at,
                5.0,
                5.0,
            )
        })
        .collect();
    Centreline::open(frames).unwrap()
}

#[test]
fn a_point_to_point_road_shares_its_checkpoints_from_start_gate_to_finish() {
    let mut spec = SceneSpec::new("hill");
    spec.ends = Some(RoadEnds {
        start_m: 100.0,
        finish_m: 400.0,
    });
    let xs: Vec<f64> = time_attack_checkpoints(&road(500), &spec)
        .iter()
        .map(|c| c.position.x)
        .collect();
    assert_eq!(xs.len(), CHECKPOINT_SHARES.len());
    for (x, want) in xs.iter().zip([100.0, 200.0, 300.0]) {
        assert!((x - want).abs() < 1e-9, "{x} vs {want}");
    }
}

#[test]
fn checkpoints_face_the_direction_of_travel() {
    let mut spec = SceneSpec::new("hill");
    spec.ends = Some(RoadEnds {
        start_m: 10.0,
        finish_m: 40.0,
    });
    let first = time_attack_checkpoints(&road(50), &spec)[0];
    assert!((first.forward - Vec3::new(1.0, 0.0, 0.0)).length() < 1e-9);
}

#[test]
fn a_lap_starts_at_its_timing_line_and_wraps_round() {
    let line = OvalSpec::default().centreline().unwrap();
    let mut spec = SceneSpec::new("oval");
    spec.timing_start = 0.5;
    let checkpoints = time_attack_checkpoints(&line, &spec);
    // The first is on the timing line, half a lap from the start line.
    let timing = line.sample_at(0.5 * line.length()).position;
    assert!((checkpoints[0].position - timing).length() < 1e-9);
    // The last is two thirds on from there, past the start line.
    let last = line.sample_at((0.5 + 2.0 / 3.0) * line.length()).position;
    assert!((checkpoints[2].position - last).length() < 1e-9);
}
