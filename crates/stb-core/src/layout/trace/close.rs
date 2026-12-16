//! Making a closed trace a circuit. The pieces are rotated so the lap starts on the
//! longest straight (where a start line and grid go); the corners' turns are evened out
//! so the lap turns a whole number of times; and the straights' lengths are nudged, as
//! little as possible, so the last element ends where the first starts.

use std::f64::consts::TAU;

use super::segment::{Piece, SegmentRules, join_neighbours};
use crate::layout::{ElementSpec, LayoutError, MIN_STRAIGHT_LENGTH_M, TrackSpec, build_layout};

/// Rounds of nudging the straights; a straight held at its shortest leaves the next
/// round to the others.
const CLOSE_ROUNDS: usize = 3;
/// Below this share of the most it could be (the determinant over the squared trace) the
/// straights point too nearly one way to close a gap in every direction.
const MIN_SPREAD: f64 = 1e-3;

/// The lap's pieces joined across the seam where the clicks started (when the last and
/// first are one element) and turned so the longest straight comes first.
pub(super) fn start_on_longest_straight(pieces: &[Piece], rules: &SegmentRules) -> Vec<Piece> {
    // Step 1: put the last piece in front, so the seam is joined like any other pair.
    let mut lap: Vec<Piece> = pieces.to_vec();
    if lap.len() > 1 {
        let last = lap.pop().expect("more than one piece");
        lap.insert(0, last);
        lap = join_neighbours(&lap, rules);
    }
    // Step 2: start on the longest straight, if there is one.
    let longest = lap
        .iter()
        .enumerate()
        .filter(|(_, p)| p.is_straight())
        .max_by(|a, b| a.1.length_m.total_cmp(&b.1.length_m))
        .map_or(0, |(i, _)| i);
    lap.rotate_left(longest);
    lap
}

/// Spreads what the pieces turn short of (or past) a whole number of turns over every
/// corner, in proportion to its own turn, so the lap's heading comes back round. Each
/// piece's start heading follows.
pub(super) fn balance_turns(pieces: &mut [Piece]) {
    // Step 1: the total turn and the nearest whole number of turns to it.
    let total: f64 = pieces.iter().map(|p| p.turn_rad).sum();
    let whole = (total / TAU).round() * TAU;
    let size: f64 = pieces.iter().map(|p| p.turn_rad.abs()).sum();
    if size <= 0.0 {
        return;
    }
    // Step 2: each corner takes its share of the shortfall, which never flips it.
    let share = (whole - total) / size;
    let mut heading = pieces[0].heading_rad;
    for piece in pieces {
        piece.turn_rad += share * piece.turn_rad.abs();
        piece.heading_rad = heading;
        heading += piece.turn_rad;
    }
}

/// The 2×2 solve of the smallest straight-length changes that shift the end by `gap`,
/// given each straight's direction: the minimum-norm solution of `Σ δᵢ uᵢ = gap`.
/// `None` when the straights do not point in two independent directions.
pub(super) fn length_changes(directions: &[(f64, f64)], gap: (f64, f64)) -> Option<Vec<f64>> {
    // Step 1: the matrix Σ uᵢ uᵢᵀ.
    let (mut a, mut b, mut d) = (0.0, 0.0, 0.0);
    for &(ux, uy) in directions {
        (a, b, d) = (a + ux * ux, b + ux * uy, d + uy * uy);
    }
    let det = a * d - b * b;
    if det <= MIN_SPREAD * (a + d) * (a + d) {
        return None;
    }
    // Step 2: λ = M⁻¹ gap, and each change is its direction dotted with λ.
    let lx = (d * gap.0 - b * gap.1) / det;
    let ly = (a * gap.1 - b * gap.0) / det;
    Some(
        directions
            .iter()
            .map(|&(ux, uy)| ux * lx + uy * ly)
            .collect(),
    )
}

/// Nudges the straights' lengths so the open layout's end meets its start. Straights
/// never go below the shortest a straight may be. A trace whose straights cannot close
/// it is left as it is (it still builds, open, for Auto-close).
///
/// # Errors
/// [`LayoutError`] if the layout does not build.
pub(super) fn close_gap(track: &mut TrackSpec) -> Result<(), LayoutError> {
    let mut open = track.clone();
    open.closed = false;
    for _ in 0..CLOSE_ROUNDS {
        // Step 1: the gap from the end back to the start, and each free straight's direction.
        let layout = build_layout(&open)?;
        let (first, last) = (
            layout.samples[0].pose,
            layout.samples[layout.samples.len() - 1].pose,
        );
        let gap = (first.x - last.x, first.y - last.y);
        let free: Vec<usize> = (0..open.elements.len())
            .filter(|&i| matches!(&open.elements[i], ElementSpec::Straight(s) if s.length_m.unwrap_or(0.0) > MIN_STRAIGHT_LENGTH_M))
            .collect();
        let directions: Vec<(f64, f64)> = free
            .iter()
            .map(|&i| layout.track_at(layout.element_starts[i]).pose.heading)
            .map(|h| (h.cos(), h.sin()))
            .collect();
        // Step 2: change each free straight by its share, never below the shortest.
        let Some(changes) = length_changes(&directions, gap) else {
            break;
        };
        for (&i, change) in free.iter().zip(changes) {
            if let ElementSpec::Straight(s) = &mut open.elements[i] {
                s.length_m = s.length_m.map(|l| (l + change).max(MIN_STRAIGHT_LENGTH_M));
            }
        }
    }
    // Step 3: keep the nudged lengths only if they close the lap.
    open.closed = true;
    if build_layout(&open)?.closed {
        track.elements = open.elements;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
