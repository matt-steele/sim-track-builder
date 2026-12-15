//! Unit tests for fitting the scene to a layout.

use super::*;
use crate::layout::{ApexType, CornerSpec, ElementSpec, StraightSpec, TrackSpec, TurnDirection};
use crate::track::CentrelineSource;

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
fn the_start_moves_onto_the_long_straight() {
    // The layout starts on a 50 m straight, too short for the grid; the 300 m one fits.
    let line = rectangle(300.0, 50.0, 0.5);
    let placed = start_on_straight(&line, layout()).unwrap();
    let (behind, ahead) = marker_extent(layout());
    assert!(placed.max_heading_change(-behind, ahead) <= STRAIGHT_TOLERANCE_RAD);
}

#[test]
fn layouts_without_a_long_straight_are_refused() {
    let line = rectangle(60.0, 50.0, 0.5);
    assert_eq!(
        start_on_straight(&line, layout()).unwrap_err(),
        SceneError::NotStraight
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
