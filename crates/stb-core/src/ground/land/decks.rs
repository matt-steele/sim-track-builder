//! The land under a bridge deck (T-129): where the road passes over itself, the deck
//! is no seam and no hole, so the land runs on under it, shaped by the lower road and
//! everything else round it, and kept [`OVERPASS_CLEARANCE_M`] clear below the deck.
//!
//! The deck's edges over the land are open edges of the road mesh, so the land meets
//! them in one sharp drop rather than a slope a wheel could catch on: each edge line is
//! a chain of constraint edges (a *tie*) at the cleared height (or at the deck's own
//! height where the land there is that high anyway), from the deck's last
//! frame on the ground (at the deck's own height) to its first frame on the ground
//! again. A tie is the land's own shape, not a seam: it never pulls the ground round it.

use super::HoleIndex;
use super::seams::{SeamIndex, conform};
use crate::ground::{GroundVertex, Landform};
use crate::layout::PlanPoint;
use crate::terrain::{BlendSpec, OVERPASS_CLEARANCE_M};
use soften::{TiePoint, soften};

mod soften;

/// Longest piece of the tie across a deck's end, as a share of the land's grid
/// spacing (1 m on the default 4 m grid): grid points are kept half a spacing from
/// every tie vertex, so with pieces this short none comes so close to the tie that the
/// land under the deck's end stands as a wall (T-086).
pub const END_TIE_SHARE: f64 = 0.25;

/// A bridge deck: its outer edges (left, right), frame by frame, from the last frame
/// on the ground before it to the first one after, at the deck's height.
pub type Deck = Vec<[GroundVertex; 2]>;

/// How the land's height is worked out at any point: blended into the seams, then
/// kept clear under the decks.
pub(super) struct Shaping<'a> {
    /// The seams near each point.
    pub(super) index: SeamIndex,
    /// Where the land is left out.
    pub(super) holes: HoleIndex,
    /// The decks the land passes under.
    pub(super) decks: &'a [Deck],
    /// How the land blends into the seams.
    pub(super) blend: BlendSpec,
    /// The natural ground.
    pub(super) land: &'a Landform<'a>,
    /// Longest piece of a tie across a deck's end, metres (see [`END_TIE_SHARE`]).
    pub(super) tie_step_m: f64,
}

impl Shaping<'_> {
    /// The land's height at `p`: the natural ground blended into every seam in reach,
    /// lowered to stay clear under any deck over it (hidden under the deck, since the
    /// ties at its edges decide what shows).
    pub(super) fn height(&self, p: PlanPoint) -> f64 {
        let height = self.blended(p);
        deck_over(self.decks, p).map_or(height, |deck| height.min(deck - OVERPASS_CLEARANCE_M))
    }

    /// The natural ground at `p` blended into every seam in reach.
    fn blended(&self, p: PlanPoint) -> f64 {
        conform(&self.index, p, self.land.height_at(p), &self.blend)
    }

    /// The ties under every deck (see the module notes): both edge lines, broken where
    /// they cross into a hole (the lower road), and a line across each end of the deck.
    pub(super) fn ties(&self) -> Vec<Vec<GroundVertex>> {
        let mut ties = Vec::new();
        for deck in self.decks {
            for side in 0..2 {
                ties.extend(self.edge_ties(deck, side));
            }
            for end in [deck.first(), deck.last()].into_iter().flatten() {
                ties.push(end_tie(end, self.tie_step_m));
            }
        }
        ties
    }

    /// The chains along `deck`'s `side` edge (0 left, 1 right): its ends at the deck's
    /// height, the frames between where the land there is well clear of the deck at the
    /// land's height, elsewhere meeting the deck (see [`edge_height`]), each chain ending
    /// where the edge enters a hole.
    fn edge_ties(&self, deck: &Deck, side: usize) -> Vec<Vec<GroundVertex>> {
        let last = deck.len().saturating_sub(1);
        let mut chains: Vec<Vec<TiePoint>> = vec![Vec::new()];
        for (k, frame) in deck.iter().enumerate() {
            let edge = frame[side];
            let p = edge.plan();
            // Inside a hole: end this chain; the next one starts past the hole.
            if k != 0 && k != last && self.holes.contains(p) {
                chains.push(Vec::new());
                continue;
            }
            let height_m = if k == 0 || k == last {
                edge.height_m
            } else {
                edge_height(self.blended(p), edge.height_m)
            };
            if let Some(chain) = chains.last_mut() {
                chain.push((GroundVertex { height_m, ..edge }, edge.height_m));
            }
        }
        // Step 2: each chain eased down from the deck where it leaves it.
        chains.retain(|c| c.len() > 1);
        chains.into_iter().map(soften).collect()
    }
}

/// The tie across a deck's end from its left edge `l` to its right edge `r`, at the
/// deck's height, in pieces no longer than `step_m`.
fn end_tie([l, r]: &[GroundVertex; 2], step_m: f64) -> Vec<GroundVertex> {
    // Evenly spaced points on the straight line between the edges, both ends included.
    let pieces = ((l.x - r.x).hypot(l.y - r.y) / step_m).ceil().max(1.0) as usize;
    (0..=pieces)
        .map(|k| {
            let t = k as f64 / pieces as f64;
            GroundVertex {
                x: l.x + (r.x - l.x) * t,
                y: l.y + (r.y - l.y) * t,
                height_m: l.height_m + (r.height_m - l.height_m) * t,
            }
        })
        .collect()
}

/// The land's height at a deck's edge at `deck_m`, where it would be at `ground_m`:
/// unchanged where it is at least [`OVERPASS_CLEARANCE_M`] below the deck, otherwise
/// meeting the deck's edge as at any road edge (near a bridge's ends, or along a deck
/// at grade or in a cutting), so no trench runs beside it. Either way the land past the
/// edge is level with it or clearly another level.
fn edge_height(ground_m: f64, deck_m: f64) -> f64 {
    if ground_m > deck_m - OVERPASS_CLEARANCE_M {
        deck_m
    } else {
        ground_m
    }
}

/// The height of the lowest deck over `p`, if any deck is.
fn deck_over(decks: &[Deck], p: PlanPoint) -> Option<f64> {
    decks
        .iter()
        .filter_map(|deck| height_on(deck, p))
        .min_by(f64::total_cmp)
}

/// The height of `deck` over `p`, or `None` when `p` is not under it: each piece
/// between two frames is two triangles, left to right.
fn height_on(deck: &Deck, p: PlanPoint) -> Option<f64> {
    deck.windows(2).find_map(|pair| {
        let ([l0, r0], [l1, r1]) = (pair[0], pair[1]);
        in_triangle(&[l0, r0, r1], p).or_else(|| in_triangle(&[l0, r1, l1], p))
    })
}

/// The height at `p` on the flat triangle `corners`, or `None` when `p` lies outside it.
fn in_triangle(corners: &[GroundVertex; 3], p: PlanPoint) -> Option<f64> {
    // Barycentric weights from the signed areas.
    let [a, b, c] = corners;
    let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
    if area == 0.0 {
        return None;
    }
    let wb = ((p.0 - a.x) * (c.y - a.y) - (c.x - a.x) * (p.1 - a.y)) / area;
    let wc = ((b.x - a.x) * (p.1 - a.y) - (p.0 - a.x) * (b.y - a.y)) / area;
    let wa = 1.0 - wb - wc;
    (wa >= 0.0 && wb >= 0.0 && wc >= 0.0)
        .then_some(wa * a.height_m + wb * b.height_m + wc * c.height_m)
}

#[cfg(test)]
mod tests;
