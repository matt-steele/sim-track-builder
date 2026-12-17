//! Unit tests for the main road's bridges.

use super::*;
use crate::math::Vec3;
use crate::pit::structure::Part;

/// A 10 m wide frame at (`x`, `y`, `z`) heading along `dir`.
fn frame(x: f64, y: f64, z: f64, dir: Vec3, distance: f64) -> Frame {
    Frame::flat(Vec3::new(x, y, z), dir, distance, 5.0, 5.0)
}

/// An open road: along X at 0 m from x = -80 to 80, a long detour, then back along Z
/// over the first stretch at 8 m, from z = 80 to -80, every 2 m.
fn crossing_road() -> Vec<Frame> {
    let east = Vec3::new(1.0, 0.0, 0.0);
    let south = Vec3::new(0.0, 0.0, -1.0);
    let mut frames: Vec<Frame> = (-40..=40)
        .map(|i| frame(f64::from(i) * 2.0, 0.0, 0.0, east, 0.0))
        .collect();
    frames.push(frame(300.0, 8.0, 300.0, south, 0.0));
    frames.extend((-40..=40).map(|i| frame(0.0, 8.0, -f64::from(i) * 2.0, south, 0.0)));
    frames
}

/// How many beams of `part` there are.
fn count(beams: &PitStructure, part: Part) -> usize {
    beams.iter().filter(|b| b.part == part).count()
}

#[test]
fn a_road_over_itself_gets_a_slab_parapets_and_abutments() {
    let beams = road_beams(
        &crossing_road(),
        false,
        (&Bridge::default(), &Tunnel::default()),
    );
    assert_eq!(count(&beams, Part::Slab), 1);
    assert_eq!(count(&beams, Part::Parapet), 2);
    assert_eq!(count(&beams, Part::Abutment), 2);
    assert_eq!(count(&beams, Part::Pier), 0);
    // The slab spans the deck, which stands highest over the lower road.
    let slab = beams.iter().find(|b| b.part == Part::Slab).unwrap();
    assert!(slab.sections.len() > 10);
}

#[test]
fn piers_stand_under_the_deck_clear_of_the_lower_road() {
    let bridge = Bridge {
        pier_spacing_m: 6.0,
        ..Bridge::default()
    };
    let beams = road_beams(&crossing_road(), false, (&bridge, &Tunnel::default()));
    assert!(count(&beams, Part::Pier) > 0);
    // Every pier keeps clear of the lower road (along X at |z| < 5).
    for pier in beams.iter().filter(|b| b.part == Part::Pier) {
        assert!(pier.sections.iter().all(|s| s[0].z.abs() > 5.0));
    }
}

#[test]
fn parts_set_to_zero_are_left_out() {
    let bridge = Bridge {
        deck_thickness_m: 0.0,
        parapet_height_m: 0.0,
        abutment_m: 0.0,
        ..Bridge::default()
    };
    assert!(road_beams(&crossing_road(), false, (&bridge, &Tunnel::default())).is_empty());
}

#[test]
fn a_road_that_never_crosses_itself_has_no_bridge() {
    let east = Vec3::new(1.0, 0.0, 0.0);
    let flat: Vec<Frame> = (0..50)
        .map(|i| frame(f64::from(i) * 2.0, 0.0, 0.0, east, 0.0))
        .collect();
    assert!(road_beams(&flat, false, (&Bridge::default(), &Tunnel::default())).is_empty());
    assert!(road_beams(&[], true, (&Bridge::default(), &Tunnel::default())).is_empty());
}

#[test]
fn a_deck_wrapping_past_a_loops_start_is_one_bridge() {
    // The crossing road as a loop, started in the middle of its deck.
    let mut frames = crossing_road();
    let shift = frames.len() - 41;
    frames.rotate_left(shift);
    let beams = road_beams(&frames, true, (&Bridge::default(), &Tunnel::default()));
    assert_eq!(count(&beams, Part::Slab), 1);
}

#[test]
fn the_deck_lane_measures_distance_along_the_deck_and_falls_to_the_ground() {
    let frames = crossing_road();
    let samples: Vec<RoadSample> = frames.iter().map(RoadSample::from_frame).collect();
    let found = Overpasses::find(&samples);
    let (first, count) = found.runs(true)[0];
    let deck = DeckLane::new(&frames, &found, first, count);
    // Distances start at zero and grow by the 2 m spacing.
    assert!(deck.frames[0].distance.abs() < 1e-9);
    assert!((deck.frames[1].distance - 2.0).abs() < 1e-9);
    // Over the lower road the deck is its full height up; at its ends it is nearly on the ground.
    let middle = deck.raises[count / 2];
    assert!((middle - 8.0).abs() < 1e-9);
    assert!(deck.raises[0] < 1.0 && deck.raises[count - 1] < 1.0);
    assert_eq!(deck.view().frames.len(), count);
    // Only the high middle is deck; the approach either side is not.
    assert!(deck.decks[count / 2] && !deck.decks[0] && !deck.decks[count - 1]);
}

/// A tunnel with 0.6 m walls.
fn built() -> Tunnel {
    Tunnel {
        wall_thickness_m: 0.6,
        ..Tunnel::default()
    }
}

#[test]
fn a_tunnel_adds_a_roof_and_walls_under_the_bridge_and_keeps_the_bridge() {
    let beams = road_beams(&crossing_road(), false, (&Bridge::default(), &built()));
    assert_eq!(count(&beams, Part::Slab), 1);
    assert_eq!(count(&beams, Part::Roof), 1);
    assert_eq!(count(&beams, Part::TunnelWall), 2);
    // Every tunnel beam lies under the deck and over the lower road's ground.
    for beam in beams.iter().filter(|b| b.part == Part::Roof) {
        assert!(
            beam.sections
                .iter()
                .flatten()
                .all(|p| p.y < 8.0 && p.y > 0.0)
        );
    }
}

#[test]
fn a_tunnel_that_wraps_a_loops_start_is_one_tunnel() {
    // The crossing road as a loop, started in the middle of the lower road.
    let mut frames = crossing_road();
    frames.rotate_left(40);
    let beams = road_beams(&frames, true, (&Bridge::default(), &built()));
    assert_eq!(count(&beams, Part::Roof), 1);
}

#[test]
fn a_tunnel_without_a_crossing_adds_nothing() {
    let east = Vec3::new(1.0, 0.0, 0.0);
    let flat: Vec<Frame> = (0..50)
        .map(|i| frame(f64::from(i) * 2.0, 0.0, 0.0, east, 0.0))
        .collect();
    assert!(road_beams(&flat, false, (&Bridge::default(), &built())).is_empty());
}
