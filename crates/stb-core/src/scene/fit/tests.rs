//! Unit tests for fitting the scene to a layout.

use super::*;
use crate::grid::GridShape;
use crate::layout::{ApexType, CornerSpec, ElementSpec, StraightSpec, TrackSpec, TurnDirection};
use crate::track::{CentrelineSource, Frame};

/// A closed rectangle: two straights of `long` metres, two of `short`, four right 90° corners.
fn rectangle(long: f64, short: f64, tightness: f64) -> Centreline {
    let mut elements = Vec::new();
    for side in [short, long, short, long] {
        elements.push(ElementSpec::Straight(StraightSpec {
            width_m: 10.0,
            length_m: Some(side),
        }));
        elements.push(ElementSpec::Corner(CornerSpec {
            width_m: 10.0,
            direction: TurnDirection::Right,
            tightness,
            turn_deg: 90.0,
            radius_change: 0.0,
            width_change: 0.0,
            apex_type: ApexType::Single,
        }));
    }
    TrackSpec {
        elements,
        closed: true,
        ..TrackSpec::default()
    }
    .centreline()
    .unwrap()
}

/// The default grid and pits.
fn layout() -> MarkerLayout {
    MarkerLayout {
        grid_slots: 12,
        pit_boxes: 12,
    }
}

#[test]
fn restarting_rebases_distances() {
    let line = rectangle(300.0, 50.0, 0.5);
    let moved = starting_at(&line, 100.0).unwrap();
    assert_eq!(moved.len(), line.len());
    assert_eq!(moved.frames()[0].distance, 0.0);
    assert!((moved.frames()[0].position.x - line.sample_at(100.0).position.x).abs() < 0.5);
    // Past the end wraps round.
    assert!(starting_at(&line, line.length() + 1.0).is_ok());
}

#[test]
fn the_start_sample_is_the_first_at_or_after_the_distance() {
    // A distance between samples moves on to the next one; past the end wraps round.
    let line = rectangle(300.0, 50.0, 0.5);
    let frames = line.frames();
    let between = f64::midpoint(frames[3].distance, frames[4].distance);
    assert_eq!(start_sample_distance(&line, between), frames[4].distance);
    assert_eq!(
        start_sample_distance(&line, frames[4].distance),
        frames[4].distance
    );
    assert_eq!(
        start_sample_distance(&line, line.length() + between),
        frames[4].distance
    );
    // Past the last sample comes the first again.
    let last = frames[frames.len() - 1].distance;
    assert_eq!(
        start_sample_distance(&line, f64::midpoint(last, line.length())),
        0.0
    );
    // And starting_at re-bases on that same sample.
    let moved = starting_at(&line, between).unwrap();
    assert_eq!(moved.frames()[0].position, frames[4].position);
}

#[test]
fn the_start_moves_onto_the_long_straight() {
    // The layout starts on a 50 m straight, too short for the grid; the 300 m one fits.
    let line = rectangle(300.0, 50.0, 0.5);
    let placed = start_on_straight(&line, layout(), &GridShape::default()).unwrap();
    let (behind, ahead) = marker_extent(layout(), &GridShape::default());
    assert!(placed.max_heading_change(-behind, ahead) <= STRAIGHT_TOLERANCE_RAD);
}

#[test]
fn layouts_without_a_long_straight_are_refused() {
    let line = rectangle(60.0, 50.0, 0.5);
    assert_eq!(
        start_on_straight(&line, layout(), &GridShape::default()).unwrap_err(),
        SceneError::NotStraight(172.0)
    );
}

#[test]
fn a_short_straight_gets_as_many_markers_as_fit() {
    // 60 m straights hold fewer than the 172 m the default dozen need.
    let line = rectangle(60.0, 50.0, 0.5);
    let (placed, fitted) = fit_markers(&line, layout(), &GridShape::default()).unwrap();
    assert!(fitted.grid_slots >= 1 && fitted.grid_slots < 12);
    assert_eq!(fitted.grid_slots, fitted.pit_boxes);
    let (behind, ahead) = marker_extent(fitted, &GridShape::default());
    assert!(placed.max_heading_change(-behind, ahead) <= STRAIGHT_TOLERANCE_RAD);
    // One more of each would not fit anywhere.
    let more = MarkerLayout {
        grid_slots: fitted.grid_slots + 1,
        pit_boxes: fitted.pit_boxes + 1,
    };
    assert!(start_on_straight(&line, more, &GridShape::default()).is_err());
}

#[test]
fn a_long_straight_keeps_the_full_count() {
    let line = rectangle(300.0, 50.0, 0.5);
    let (_, fitted) = fit_markers(&line, layout(), &GridShape::default()).unwrap();
    assert_eq!(fitted, layout());
}

#[test]
fn uneven_counts_shrink_together_but_never_grow() {
    let line = rectangle(60.0, 50.0, 0.5);
    let wanted = MarkerLayout {
        grid_slots: 2,
        pit_boxes: 20,
    };
    let (_, fitted) = fit_markers(&line, wanted, &GridShape::default()).unwrap();
    assert_eq!(fitted.grid_slots, 2);
    assert!(fitted.pit_boxes < 20);
}

#[test]
fn no_straight_for_even_one_slot_says_how_long_one_must_be() {
    // 20 m straights are shorter than the 40 m one slot and one box need.
    let line = rectangle(20.0, 20.0, 0.5);
    assert_eq!(
        fit_markers(&line, layout(), &GridShape::default()).unwrap_err(),
        SceneError::NotStraight(40.0)
    );
}

#[test]
fn grass_narrows_for_tight_turns() {
    let hairpins = rectangle(300.0, 50.0, 1.0);
    let fitted = fit_grass_width(&hairpins, 30.0);
    assert!((MIN_GRASS_M..30.0).contains(&fitted));
    let sweepers = rectangle(300.0, 50.0, 0.0);
    assert_eq!(fit_grass_width(&sweepers, 30.0), 30.0);
}

#[test]
fn float_noise_does_not_move_the_start_to_a_later_straight() {
    // The first straight's headings wobble by 1e-7 rad (as sampled layouts do); the
    // second is exact. Both are straight, so the first one keeps the start.
    let oval = crate::track::OvalSpec::default();
    let line = oval.centreline().unwrap();
    let frames = line
        .frames()
        .iter()
        .enumerate()
        .map(|(i, f)| {
            if f.distance >= oval.straight_m {
                return *f;
            }
            let wobble = if i % 2 == 0 { 1e-7 } else { -1e-7 };
            Frame::flat(
                f.position,
                f.forward + f.side * wobble,
                f.distance,
                7.0,
                7.0,
            )
        })
        .collect();
    let noisy = Centreline::new(frames, line.length()).unwrap();
    let start = straightest_start(&noisy, SMALLEST_MARKERS, &GridShape::default()).unwrap();
    assert!(start < oval.straight_m, "start {start}");
}
