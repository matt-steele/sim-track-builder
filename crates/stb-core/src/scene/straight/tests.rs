//! Unit tests for placing the start line on a chosen straight.

use super::*;
use crate::grid::GridShape;

/// The export's default dozen slots and boxes.
const DOZEN: MarkerLayout = MarkerLayout {
    grid_slots: 12,
    pit_boxes: 12,
};

#[test]
fn a_long_straight_holds_everything_with_the_spare_room_shared() {
    // A dozen need 64 m behind and 108 m ahead; 200 m leaves 28 m, 14 m each side.
    let fit = fit_on_straight(200.0, None, DOZEN, &GridShape::default()).unwrap();
    assert_eq!(fit.markers, DOZEN);
    assert!((fit.line_m - 78.0).abs() < 1e-9, "{}", fit.line_m);
}

#[test]
fn a_short_straight_holds_as_many_as_fit() {
    let fit = fit_on_straight(96.0, None, DOZEN, &GridShape::default()).unwrap();
    assert!(fit.markers.grid_slots < 12);
    assert_eq!(fit.markers.grid_slots, fit.markers.pit_boxes);
    let (behind, ahead) = marker_extent(fit.markers, &GridShape::default());
    assert!(fit.line_m >= behind && 96.0 - fit.line_m >= ahead);
}

#[test]
fn a_dragged_line_trades_grid_room_for_pit_room() {
    // Near the start of the straight there is little room behind for the grid.
    let early = fit_on_straight(200.0, Some(30.0), DOZEN, &GridShape::default()).unwrap();
    let late = fit_on_straight(200.0, Some(76.0), DOZEN, &GridShape::default()).unwrap();
    assert!((early.line_m - 30.0).abs() < 1e-9);
    assert!(early.markers.grid_slots < late.markers.grid_slots);
    assert_eq!(late.markers, DOZEN);
}

#[test]
fn a_line_too_near_an_end_is_moved_to_where_one_of_each_fits() {
    let (behind, ahead) = marker_extent(SMALLEST_MARKERS, &GridShape::default());
    let start = fit_on_straight(100.0, Some(0.0), DOZEN, &GridShape::default()).unwrap();
    assert!((start.line_m - behind).abs() < 1e-9);
    // Only the front row fits behind a line that close to the start.
    assert!(start.markers.grid_slots <= 2);
    let end = fit_on_straight(100.0, Some(500.0), DOZEN, &GridShape::default()).unwrap();
    assert!((end.line_m - (100.0 - ahead)).abs() < 1e-9);
}

#[test]
fn a_straight_shorter_than_one_slot_and_box_is_refused() {
    assert_eq!(
        fit_on_straight(30.0, None, DOZEN, &GridShape::default()),
        Err(SceneError::StartTooShort(40.0))
    );
    assert!(fit_on_straight(f64::NAN, None, DOZEN, &GridShape::default()).is_err());
}

#[test]
fn asking_for_none_still_places_one_of_each() {
    let none = MarkerLayout {
        grid_slots: 0,
        pit_boxes: 0,
    };
    let fit = fit_on_straight(100.0, None, none, &GridShape::default()).unwrap();
    assert_eq!(fit.markers, SMALLEST_MARKERS);
}

#[test]
fn boxes_beside_the_grid_fit_more_slots_on_a_short_straight() {
    // T-074: on 96 m, boxes ahead of the line cap the count; boxes beside the grid do not.
    let ahead = fit_on_straight(96.0, None, DOZEN, &GridShape::default()).unwrap();
    let beside = GridShape {
        pit_first_m: -40.0,
        ..GridShape::default()
    };
    let fit = fit_on_straight(96.0, None, DOZEN, &beside).unwrap();
    assert!(fit.markers.grid_slots > ahead.markers.grid_slots);
    assert_eq!(fit.markers.grid_slots, fit.markers.pit_boxes);
}
