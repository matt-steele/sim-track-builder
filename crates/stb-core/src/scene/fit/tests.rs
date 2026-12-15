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
        SceneError::NotStraight(168.0)
    );
}

#[test]
fn a_short_straight_gets_as_many_markers_as_fit() {
    // 60 m straights hold fewer than the 168 m the default dozen need.
    let line = rectangle(60.0, 50.0, 0.5);
    let (placed, fitted) = fit_markers(&line, layout(), None).unwrap();
    assert!(fitted.grid_slots >= 1 && fitted.grid_slots < 12);
    assert_eq!(fitted.grid_slots, fitted.pit_boxes);
    let (behind, ahead) = marker_extent(fitted);
    assert!(placed.max_heading_change(-behind, ahead) <= STRAIGHT_TOLERANCE_RAD);
    // One more of each would not fit anywhere.
    let more = MarkerLayout {
        grid_slots: fitted.grid_slots + 1,
        pit_boxes: fitted.pit_boxes + 1,
    };
    assert!(start_on_straight(&line, more).is_err());
}

#[test]
fn a_long_straight_keeps_the_full_count() {
    let line = rectangle(300.0, 50.0, 0.5);
    let (_, fitted) = fit_markers(&line, layout(), None).unwrap();
    assert_eq!(fitted, layout());
}

#[test]
fn uneven_counts_shrink_together_but_never_grow() {
    let line = rectangle(60.0, 50.0, 0.5);
    let wanted = MarkerLayout {
        grid_slots: 2,
        pit_boxes: 20,
    };
    let (_, fitted) = fit_markers(&line, wanted, None).unwrap();
    assert_eq!(fitted.grid_slots, 2);
    assert!(fitted.pit_boxes < 20);
}

#[test]
fn no_straight_for_even_one_slot_says_how_long_one_must_be() {
    // 20 m straights are shorter than the 40 m one slot and one box need.
    let line = rectangle(20.0, 20.0, 0.5);
    assert_eq!(
        fit_markers(&line, layout(), None).unwrap_err(),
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
fn a_chosen_stretch_holds_the_start_line_and_markers() {
    // The 300 m straights start after the first 50 m one and its corner.
    let line = rectangle(300.0, 50.0, 0.5);
    let (behind, ahead) = marker_extent(layout());
    // Pick the second long straight by finding a stretch of it on the original line.
    let within = (line.length() - 300.0 - 40.0, line.length() - 40.0);
    let placed = start_within(&line, layout(), Some(within)).unwrap();
    let origin = placed.frames()[0].position;
    let inside = (0..=150)
        .map(|k| within.0 + behind + f64::from(k) * (within.1 - within.0 - behind - ahead) / 150.0)
        .any(|d| (line.sample_at(d).position - origin).length() < 2.0);
    assert!(inside, "the start line is inside the chosen stretch");
}

#[test]
fn a_chosen_stretch_too_short_says_so() {
    let line = rectangle(300.0, 50.0, 0.5);
    assert_eq!(
        start_within(&line, layout(), Some((0.0, 50.0))).unwrap_err(),
        SceneError::StartTooShort(168.0)
    );
    // Fitting shrinks the grid to what fits, and refuses below one slot and box.
    let (_, fitted) = fit_markers(&line, layout(), Some((0.0, 50.0))).unwrap();
    assert!(fitted.grid_slots < 12);
    assert_eq!(
        fit_markers(&line, layout(), Some((0.0, 20.0))).unwrap_err(),
        SceneError::StartTooShort(40.0)
    );
}
