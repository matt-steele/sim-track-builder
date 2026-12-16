//! The pieces of a fitted trace as editor elements, and the limits each piece's size
//! must stay within so the element builds exactly the size the fit chose.

use super::segment::Piece;
use crate::layout::{
    ApexType, CornerSpec, ElementSpec, MAX_CORNER_RADIUS_M, MAX_TURN_DEG, MIN_STRAIGHT_LENGTH_M,
    StraightSpec, TurnDirection, corner_radius_range, minimum_length_m, tightness_for_radius,
};

/// How many elements a piece becomes: one, or for a corner that turns more than one
/// corner may, that many equal corners.
pub(super) fn parts(piece: &Piece) -> usize {
    if piece.is_straight() {
        return 1;
    }
    (piece.turn_rad.abs().to_degrees() / MAX_TURN_DEG)
        .ceil()
        .max(1.0) as usize
}

/// The element(s) for one piece: a straight, or a corner split into [`parts`] equal
/// corners.
pub(super) fn piece_elements(piece: &Piece, width_m: f64) -> Vec<ElementSpec> {
    if piece.is_straight() {
        return vec![ElementSpec::Straight(StraightSpec {
            width_m,
            length_m: Some(piece.length_m),
        })];
    }
    let count = parts(piece);
    let corner = CornerSpec {
        width_m,
        direction: if piece.turn_rad > 0.0 {
            TurnDirection::Left
        } else {
            TurnDirection::Right
        },
        tightness: tightness_for_radius(width_m, piece.radius_m()),
        turn_deg: piece.turn_rad.abs().to_degrees() / count as f64,
        radius_change: 0.0,
        width_change: 0.0,
        apex_type: ApexType::Single,
    };
    vec![ElementSpec::Corner(corner); count]
}

/// The `(lowest, highest)` size a piece may be given: a straight's length from the
/// shortest a straight may be, or a corner's radius from the tightest its width and
/// turn allow (a hairpin, or wider when the inside edge would fold) to
/// [`MAX_CORNER_RADIUS_M`].
pub(super) fn size_bounds(piece: &Piece, width_m: f64) -> (f64, f64) {
    if piece.is_straight() {
        return (MIN_STRAIGHT_LENGTH_M, f64::INFINITY);
    }
    // The tightest of a hairpin's radius and the shortest unfolded length over its turn.
    let part_turn = piece.turn_rad.abs() / parts(piece) as f64;
    let part = &piece_elements(piece, width_m)[0];
    let folds = minimum_length_m(part) / part_turn;
    let lowest = corner_radius_range(width_m).0.max(folds);
    (lowest.min(MAX_CORNER_RADIUS_M), MAX_CORNER_RADIUS_M)
}

#[cfg(test)]
mod tests;
