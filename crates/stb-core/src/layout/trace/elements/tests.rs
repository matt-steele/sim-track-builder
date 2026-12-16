//! Unit tests for the trace's elements.

use super::*;
use crate::layout::default_corner_radius;

/// A piece of `length_m` turning `turn_rad`.
fn piece(length_m: f64, turn_rad: f64) -> Piece {
    Piece {
        start: 0,
        length_m,
        turn_rad,
        heading_rad: 0.0,
    }
}

#[test]
fn parts_splits_a_corner_past_the_most_one_may_turn() {
    assert_eq!(parts(&piece(50.0, 0.0)), 1);
    assert_eq!(parts(&piece(50.0, 1.0)), 1);
    assert_eq!(parts(&piece(50.0, -300.0_f64.to_radians())), 2);
    assert_eq!(parts(&piece(50.0, 600.0_f64.to_radians())), 3);
}

#[test]
fn piece_elements_are_a_straight_or_equal_corners() {
    assert_eq!(
        piece_elements(&piece(50.0, 0.0), 10.0),
        vec![ElementSpec::Straight(StraightSpec {
            width_m: 10.0,
            length_m: Some(50.0)
        })]
    );
    // 300° right at radius 30 m: two corners of 150°.
    let turn = -300.0_f64.to_radians();
    let corners = piece_elements(&piece(30.0 * turn.abs(), turn), 10.0);
    assert_eq!(corners.len(), 2);
    let ElementSpec::Corner(c) = &corners[0] else {
        panic!("not a corner");
    };
    assert_eq!(c.direction, TurnDirection::Right);
    assert!((c.turn_deg - 150.0).abs() < 1e-9);
    assert!((default_corner_radius(c) - 30.0).abs() < 1e-6);
}

#[test]
fn size_bounds_run_from_the_tightest_corner_to_the_widest() {
    assert_eq!(
        size_bounds(&piece(5.0, 0.0), 10.0),
        (MIN_STRAIGHT_LENGTH_M, f64::INFINITY)
    );
    // A 90° corner on 10 m track: no tighter than a hairpin (6 m) or than its inside edge
    // folding (7.5 m), no wider than the cap.
    let (low, high) = size_bounds(&piece(50.0, 1.5), 10.0);
    assert!((low - 7.5).abs() < 1e-6, "{low}");
    assert_eq!(high, MAX_CORNER_RADIUS_M);
    // A corner at its lowest bound builds exactly that radius.
    let tight = piece(low * 1.5, 1.5);
    let built = &piece_elements(&tight, 10.0)[0];
    assert!((crate::layout::effective_length_m(built) - low * 1.5).abs() < 1e-6);
}
