//! Unit tests for the tunnel beams.

use super::*;
use crate::math::Vec3;
use crate::terrain::RoadSample;

/// A 10 m wide frame at (`x`, `y`, `z`) heading along `dir`.
fn frame(x: f64, y: f64, z: f64, dir: Vec3) -> Frame {
    Frame::flat(Vec3::new(x, y, z), dir, 0.0, 5.0, 5.0)
}

/// An open road: along X at 0 m from x = -80 to 80, a long detour, then back along Z
/// over the first stretch at `deck_m`, from z = 80 to -80, every 2 m.
fn crossing_road(deck_m: f64) -> Vec<Frame> {
    let east = Vec3::new(1.0, 0.0, 0.0);
    let south = Vec3::new(0.0, 0.0, -1.0);
    let mut frames: Vec<Frame> = (-40..=40)
        .map(|i| frame(f64::from(i) * 2.0, 0.0, 0.0, east))
        .collect();
    frames.push(frame(300.0, deck_m, 300.0, south));
    frames.extend((-40..=40).map(|i| frame(0.0, deck_m, -f64::from(i) * 2.0, south)));
    frames
}

/// A tunnel with 0.6 m walls.
fn built() -> Tunnel {
    Tunnel {
        wall_thickness_m: 0.6,
        ..Tunnel::default()
    }
}

/// The beams for `frames` with the deck found as a tunnel of `min_depth_m` needs.
fn beams_for(frames: &[Frame], min_depth_m: f64, tunnel: &Tunnel) -> PitStructure {
    let samples: Vec<RoadSample> = frames.iter().map(RoadSample::from_frame).collect();
    let found = Overpasses::find_with(&samples, Some(TunnelSpec { min_depth_m }));
    tunnel_beams(frames, &found, &Bridge::default(), tunnel)
}

/// The beams of `part`.
fn of(beams: &PitStructure, part: Part) -> Vec<&Beam> {
    beams.iter().filter(|b| b.part == part).collect()
}

#[test]
fn a_covered_road_gets_a_roof_and_two_walls_under_the_deck() {
    let frames = crossing_road(8.0);
    let beams = beams_for(
        &frames,
        tunnel_spec(&Bridge::default(), &built()).min_depth_m,
        &built(),
    );
    assert_eq!(
        (
            of(&beams, Part::Roof).len(),
            of(&beams, Part::TunnelWall).len()
        ),
        (1, 2)
    );
    // The roof's top is the deck slab's underside: 8 m less the gap and the slab, and
    // its underside is the roof's thickness lower.
    let roof = of(&beams, Part::Roof)[0];
    let middle = &roof.sections[roof.sections.len() / 2];
    let slab_bottom = 8.0 - SLAB_TOP_GAP_M - Bridge::default().deck_thickness_m;
    assert!((middle[0].y - slab_bottom).abs() < 1e-9);
    assert!((middle[3].y - (slab_bottom - 0.5)).abs() < 1e-9);
    // It spans the road, the room each side and the walls: 5 + 0.5 + 0.6 m each way.
    assert!((middle[0].z.abs() - 6.1).abs() < 1e-9 && (middle[1].z.abs() - 6.1).abs() < 1e-9);
    // 13 frames, from x = -12 to 12.
    assert_eq!(roof.sections.len(), 13);
}

#[test]
fn walls_stand_beside_the_road_from_under_its_surface_to_the_roof() {
    let frames = crossing_road(8.0);
    let beams = beams_for(&frames, 5.0, &built());
    for wall in of(&beams, Part::TunnelWall) {
        let s = &wall.sections[3];
        // Inner face 5.5 m out, outer face 6.1 m; the foot sinks under the road.
        let (a, b) = (s[0].z.abs(), s[1].z.abs());
        assert!((a.min(b) - 5.5).abs() < 1e-9 && (a.max(b) - 6.1).abs() < 1e-9);
        assert!((s[2].y + FOOT_SINK_M).abs() < 1e-9);
        assert!((s[0].y - (8.0 - SLAB_TOP_GAP_M - 0.8)).abs() < 1e-9);
    }
}

#[test]
fn no_tunnel_is_built_unless_asked_for() {
    let frames = crossing_road(8.0);
    assert!(beams_for(&frames, 5.0, &Tunnel::default()).is_empty());
}

#[test]
fn a_deck_too_low_for_the_headroom_leaves_the_road_open() {
    // 4 m up: the roof's underside is 4 - 0.05 - 0.8 - 0.5 = 2.65 m over the road.
    let frames = crossing_road(4.0);
    assert!(beams_for(&frames, 3.0, &built()).is_empty());
}

#[test]
fn a_road_under_no_deck_has_no_tunnel() {
    let east = Vec3::new(1.0, 0.0, 0.0);
    let flat: Vec<Frame> = (0..50)
        .map(|i| frame(f64::from(i) * 2.0, 0.0, 0.0, east))
        .collect();
    assert!(beams_for(&flat, 5.0, &built()).is_empty());
}

#[test]
fn the_depth_a_tunnel_needs_is_headroom_roof_and_deck() {
    let spec = tunnel_spec(&Bridge::default(), &built());
    let want = MIN_HEADROOM_M + 0.5 + 0.8 + SLAB_TOP_GAP_M;
    assert!((spec.min_depth_m - want).abs() < 1e-9);
}

#[test]
fn the_headroom_is_the_room_under_the_roof_over_the_higher_edge() {
    let f = frame(0.0, 1.0, 0.0, Vec3::new(1.0, 0.0, 0.0));
    let bay = Bay {
        frame: &f,
        ceiling_m: 7.0,
    };
    assert!((bay.headroom_m(&built()) - 5.5).abs() < 1e-9);
}
