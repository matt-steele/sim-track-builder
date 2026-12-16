//! Easing a deck's edge tie down from the deck to the ground (T-221).
//!
//! Along a deck's edge the land's tie meets the deck (at the deck's height) where the
//! ground is within the overpass clearance of it, and follows the ground elsewhere (see
//! `edge_height`). Where the two meet, near a bridge's ends, the tie used to drop by
//! the whole clearance and more in one piece, and the steep triangles that made were
//! read by the ground gap check as walls, leaving centimetre gaps beside them. So the
//! tie now descends in a slope a wheel could stand on, its first step already another
//! level below the deck, never in the 5 cm to 1 m band the check calls a gap.

use crate::ground::GroundVertex;

/// How steeply the tie falls away from the deck, metres of height per metre along the
/// edge (about 56 degrees: clear of the 75 degrees the gap check takes for a wall).
pub const TIE_DROP_SLOPE: f64 = 1.5;

/// How far below the deck the first piece of a descent ends, metres: so far that even
/// half way along the piece (where the ground gap check measures against the deck's
/// open edge) the land is past the 1 m the check counts as another level, not just
/// under the deck; and still gentler than a wall on a metre-long piece.
pub const TIE_FIRST_DROP_M: f64 = 2.5;

/// A tie vertex and the height of the deck edge beside it.
pub(super) type TiePoint = (GroundVertex, f64);

/// Whether the tie at `point` meets the deck (is at its height).
fn meets_deck((tie, deck_m): &TiePoint) -> bool {
    tie.height_m >= *deck_m
}

/// How far apart two tie points are in plan, metres.
fn plan_gap(a: &GroundVertex, b: &GroundVertex) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// Raises the tie point at `k` to at most one step down from its neighbour `from`.
fn limit_from(chain: &mut [TiePoint], from: usize, k: usize) {
    // Step 1: the lowest height this point may take beside `from`.
    let gap_m = plan_gap(&chain[from].0, &chain[k].0);
    let mut lowest = chain[from].0.height_m - TIE_DROP_SLOPE * gap_m;
    // Step 2: the first piece down from a point on the deck is a whole level.
    if meets_deck(&chain[from]) {
        lowest = lowest.min(chain[k].1 - TIE_FIRST_DROP_M);
    }
    // Step 3: never lower a point, and leave those that meet the deck alone.
    if !meets_deck(&chain[k]) {
        chain[k].0.height_m = chain[k].0.height_m.max(lowest);
    }
}

/// Eases `chain` (a deck's edge, tie points in order) so no piece falls from the deck
/// faster than [`TIE_DROP_SLOPE`], working outward from every point that meets the
/// deck, both ways along the edge.
pub(super) fn soften(mut chain: Vec<TiePoint>) -> Vec<GroundVertex> {
    // Step 1: forward along the edge, then back along it.
    for k in 1..chain.len() {
        limit_from(&mut chain, k - 1, k);
    }
    for k in (0..chain.len().saturating_sub(1)).rev() {
        limit_from(&mut chain, k + 1, k);
    }
    // Step 2: the tie's vertices.
    chain.into_iter().map(|(tie, _)| tie).collect()
}

#[cfg(test)]
mod tests;
