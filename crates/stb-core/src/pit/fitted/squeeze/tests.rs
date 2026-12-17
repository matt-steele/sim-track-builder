//! Unit tests for squeezing a new pit lane onto a short straight.

use super::*;
use crate::pit::spec::Side;

#[test]
fn a_short_straight_loses_tapers_and_boxes_but_keeps_a_body() {
    let base = PitLaneSpec::beside("e1", 48.0, Side::Left);
    let squeezed = squeezed(&base, 80.0).unwrap();
    // Tapers go, flares fit the blend, and fewer boxes remain.
    assert!(squeezed.spec.entry.taper_m.abs() < 1e-12);
    assert!(squeezed.spec.exit.flare_m <= squeezed.room_m / 2.0 + 1e-9);
    assert!(squeezed.spec.boxes.count < base.boxes.count);
    // The body that remains holds the boxes it was given.
    let body = 80.0 - 2.0 * squeezed.room_m;
    let need = 2.0 * squeezed.spec.boxes.first_m
        + (squeezed.spec.boxes.count - 1) as f64 * squeezed.spec.boxes.spacing_m;
    assert!(need <= body + 1e-9, "{need} > {body}");
}

#[test]
fn a_tighter_straight_narrows_the_gap_first() {
    let base = PitLaneSpec::beside("e1", 60.0, Side::Left);
    let wide = squeezed(&base, 120.0).unwrap();
    let narrow = squeezed(&base, 60.0).unwrap();
    assert!(narrow.spec.anchor.gap_m < wide.spec.anchor.gap_m);
    assert!(narrow.spec.anchor.gap_m >= MIN_SQUEEZED_GAP_M);
}

#[test]
fn a_straight_with_no_room_for_any_body_gives_nothing() {
    let base = PitLaneSpec::beside("e1", 20.0, Side::Left);
    assert!(squeezed(&base, 30.0).is_none());
}

#[test]
fn boxes_and_blends_follow_the_room() {
    // A step-free blend still has its minimum length; a long body holds many boxes.
    assert!((blend_length_m(0.0) - MIN_SQUEEZED_BLEND_M).abs() < 1e-9);
    assert!(blend_length_m(12.0) > blend_length_m(6.0));
    assert_eq!(boxes_that_fit(5.0, 10.0, 10.0), 1);
    assert_eq!(boxes_that_fit(60.0, 5.0, 10.0), 6);
}
