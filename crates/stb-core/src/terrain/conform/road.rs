//! The road as the conform step sees it: its centre-line segments for the road's own
//! blend and for finding the road a node lies on, and a coarser copy of the same line
//! (chords about [`CHORD_M`] long) for the gap fill.
//!
//! The fill looks much further than a road's own blend (75 m against about 22 m at the
//! defaults), so on a densely sampled road it would test several times as many segments
//! per node. A chord a few samples long sits within a fraction of a metre of the samples
//! it spans, which the fill cannot tell apart at the distances it works over, so it
//! sees the chords instead: the cost of the fill stays near the cost of the blend.

use super::index::SegmentIndex;
use super::{Nearest, RoadSample, segment_distance, segment_reach_m};
use crate::math::Vec3;
use crate::terrain::GridSpec;
use crate::terrain::blend::{BlendAccumulator, BlendSpec};
use crate::terrain::fill::SeamHit;
use crate::terrain::overpass::Overpasses;

/// Longest chord of the road's line that the gap fill sees, metres. On a 15 m radius
/// hairpin it lies within about half a metre of the road (length² / 8 radius).
pub(super) const CHORD_M: f64 = 8.0;

/// What the road does to one node: the road it lies on or nearest to, and the blend
/// of every road edge near it.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Cover {
    /// The closest road found so far.
    pub(super) nearest: Option<Nearest>,
    /// Every road edge beside the node, blended (used when the node is off the road).
    pub(super) blend: BlendAccumulator,
}

/// The road's samples and chords with their segments indexed by grid block.
pub(super) struct Road<'a> {
    /// The centre-line samples; consecutive samples form a segment.
    samples: &'a [RoadSample],
    /// The segments that may reach each block of nodes, by their own blend.
    index: SegmentIndex,
    /// How the segments join up.
    ring: Ring,
    /// The same line in chords of up to [`CHORD_M`], for the gap fill (empty with it off).
    chords: Vec<RoadSample>,
    /// The chords that may reach each block of nodes, by the fill's reach.
    chord_index: SegmentIndex,
    /// The bridge deck segments over each block of nodes (T-129): only those with both
    /// ends on the deck, so the ground meets the road again at each end of a bridge.
    /// `None` when the road has no bridge, so a road without one builds no index for it.
    deck_index: Option<SegmentIndex>,
}

impl<'a> Road<'a> {
    /// The road `samples` on the grid `grid`, blended by `blend` into natural ground
    /// spanning `natural` (low, high) metres.
    pub(super) fn new(
        grid: &GridSpec,
        samples: &'a [RoadSample],
        blend: &BlendSpec,
        natural: (f64, f64),
    ) -> Self {
        // Bridge decks (T-129) shape no ground: they are left out of the road's own
        // segments and its chords, and only keep the ground clear under them.
        let decks = Overpasses::find(samples);
        let (chords, joins) = if blend.gap_fill_m > 0.0 {
            fill_line(samples, &decks)
        } else {
            (Vec::new(), Vec::new())
        };
        let fill_reach = blend.fill_reach_m();
        Self {
            samples,
            index: SegmentIndex::new(grid, samples, |k, a, b| {
                (!decks.segment_clear(k)).then(|| segment_reach_m(blend, a, b, natural))
            }),
            ring: Ring::of(samples),
            chord_index: SegmentIndex::new(grid, &chords, |k, _, _| joins[k].then_some(fill_reach)),
            chords,
            deck_index: decks.any().then(|| {
                SegmentIndex::new(grid, samples, |k, _, _| {
                    (decks.is_clear(k) && decks.is_clear(k + 1)).then_some(0.0)
                })
            }),
        }
    }

    /// Whether any segment or chord may reach node (`col`, `row`).
    pub(super) fn reaches(&self, col: usize, row: usize) -> bool {
        !self.index.near(col, row).is_empty()
            || !self.chord_index.near(col, row).is_empty()
            || self
                .deck_index
                .as_ref()
                .is_some_and(|d| !d.near(col, row).is_empty())
    }

    /// The height of the lowest bridge deck over node (`col`, `row`) at plan position
    /// `p`, if one is over it (T-129). Only the deck's own segments count, each across
    /// its length (not round its ends), so the ground behind a bridge's end is free.
    pub(super) fn deck_over(&self, p: Vec3, (col, row): (usize, usize)) -> Option<f64> {
        self.deck_index
            .as_ref()?
            .near(col, row)
            .iter()
            .filter(|&&k| alongside(&self.samples[k], &self.samples[k + 1], p))
            .map(|&k| segment_distance(&self.samples[k], &self.samples[k + 1], p.x, p.z, k))
            .filter(|found| found.beyond_edge_m <= 0.0)
            .map(|found| found.road_height_m)
            .min_by(f64::total_cmp)
    }

    /// What the road does to the node `node` at plan position `p` whose natural height
    /// is `ground`: the nearest segment within its reach, and the blend (by `blend`) of
    /// every edge near it, each edge pulling towards the road's height less `sink_m`.
    #[cfg(test)]
    pub(super) fn cover(
        &self,
        p: Vec3,
        node: (usize, usize),
        ground: f64,
        blend: &BlendSpec,
        sink_m: f64,
    ) -> Cover {
        let mut cover = Cover::default();
        self.cover_into(&mut cover, p, node, ground, blend, sink_m);
        cover
    }

    /// [`Self::cover`] added to `cover`, which may already hold other roads' (T-182): the
    /// closest road of all wins, and every road's edges blend together, so the gap fill
    /// grades between this road and the others.
    pub(super) fn cover_into(
        &self,
        cover: &mut Cover,
        p: Vec3,
        (col, row): (usize, usize),
        ground: f64,
        blend: &BlendSpec,
        sink_m: f64,
    ) {
        // The segments: the road the node is on or nearest to, and their own blend.
        for &segment in self.index.near(col, row) {
            let (a, b) = (&self.samples[segment], &self.samples[segment + 1]);
            let found = segment_distance(a, b, p.x, p.z, segment);
            if found.beyond_edge_m > self.index.reach(segment) {
                continue;
            }
            if found.beyond_edge_m > 0.0 {
                cover.blend.add_own(blend, &hit(&found, sink_m), ground);
            }
            if cover.nearest.is_none_or(|s| closer(&found, &s, self.ring)) {
                cover.nearest = Some(found);
            }
        }
        // The chords: the gap fill.
        for &chord in self.chord_index.near(col, row) {
            let (a, b) = (&self.chords[chord], &self.chords[chord + 1]);
            let found = segment_distance(a, b, p.x, p.z, chord);
            if found.beyond_edge_m > 0.0 && found.beyond_edge_m <= self.chord_index.reach(chord) {
                cover.blend.add_fill(blend, &hit(&found, sink_m), ground);
            }
        }
    }
}

/// Whether plan point `p` lies alongside the segment from `a` to `b`: between the
/// lines across the road at its two ends.
fn alongside(a: &RoadSample, b: &RoadSample, p: Vec3) -> bool {
    let (dx, dz) = (b.position.x - a.position.x, b.position.z - a.position.z);
    let along = (p.x - a.position.x) * dx + (p.z - a.position.z) * dz;
    (0.0..=dx * dx + dz * dz).contains(&along)
}

/// The edge of the road `found` as the blend sees it, pulling towards the road's height
/// less `sink_m` (just under its surface).
fn hit(found: &Nearest, sink_m: f64) -> SeamHit {
    SeamHit {
        distance_m: found.beyond_edge_m,
        height_m: found.road_height_m - sink_m,
        toward: found.toward,
        length_m: found.length_m,
        facing: found.facing,
        shape: found.shape,
        slope: found.slope,
    }
}

/// The line the gap fill sees: `samples` in chords of up to [`CHORD_M`], leaving out
/// the bridge decks in `decks`, with whether each chord joins its next (false where a
/// stretch on the ground ends at a deck, so the fill sees no chord across it).
pub(super) fn fill_line(
    samples: &[RoadSample],
    decks: &Overpasses,
) -> (Vec<RoadSample>, Vec<bool>) {
    // With no decks, the whole line.
    if !decks.any() {
        let line = chords(samples, CHORD_M);
        let joins = vec![true; line.len().saturating_sub(1)];
        return (line, joins);
    }
    // Otherwise each stretch on the ground on its own, round the loop.
    let distinct = samples.len() - usize::from(Ring::of(samples).closed);
    let (mut line, mut joins) = (Vec::new(), Vec::new());
    for (first, count) in decks.runs(false) {
        let stretch: Vec<RoadSample> = (0..count)
            .map(|k| samples[(first + k) % distinct])
            .collect();
        let part = chords(&stretch, CHORD_M);
        if !line.is_empty() {
            joins.push(false);
        }
        joins.extend(std::iter::repeat_n(true, part.len().saturating_sub(1)));
        line.extend(part);
    }
    (line, joins)
}

/// The line through `samples` in chords of up to `chord_m` (plan length): every sample
/// where the next would make the chord longer, plus the first and the last.
pub(super) fn chords(samples: &[RoadSample], chord_m: f64) -> Vec<RoadSample> {
    // Walk the samples, starting a new chord before one would grow past `chord_m`.
    let Some((first, rest)) = samples.split_first() else {
        return Vec::new();
    };
    if rest.is_empty() {
        return vec![*first];
    }
    let mut out = vec![*first];
    let mut previous = first;
    let mut length = 0.0;
    for sample in rest {
        let step = (sample.position.x - previous.position.x)
            .hypot(sample.position.z - previous.position.z);
        if length + step > chord_m && length > 0.0 {
            out.push(*previous);
            length = 0.0;
        }
        length += step;
        previous = sample;
    }
    if out.len() == 1 || out[out.len() - 1] != *previous {
        out.push(*previous);
    }
    out
}

/// How the road's segments join up, for telling a bend of one road from a crossing.
#[derive(Debug, Clone, Copy)]
pub(super) struct Ring {
    /// Number of segments.
    pub(super) segments: usize,
    /// Whether the last segment meets the first (a closed loop).
    pub(super) closed: bool,
}

impl Ring {
    /// How the segments of `samples` join: a loop repeats its first sample at the end,
    /// so its last segment meets its first.
    pub(super) fn of(samples: &[RoadSample]) -> Self {
        Self {
            segments: samples.len().saturating_sub(1),
            closed: samples.len() > 2 && samples[0].position == samples[samples.len() - 1].position,
        }
    }

    /// Whether segments `a` and `b` are the same or neighbours along the road.
    pub(super) fn neighbours(self, a: usize, b: usize) -> bool {
        let gap = a.abs_diff(b);
        gap <= 1 || (self.closed && gap + 1 == self.segments)
    }
}

/// Whether `found` should replace `best` as a node's road: the nearer road wins,
/// except where both cover the node. Neighbouring segments of one road cover a node
/// near their joint; the nearer centre wins there, because on a steep road the
/// lower neighbour would pull the ground well below the surface. Where two stretches
/// that are not neighbours cover it (a crossing), the lower road wins so the ground
/// passes under the bridge rather than up to its deck.
pub(super) fn closer(found: &Nearest, best: &Nearest, ring: Ring) -> bool {
    // Both on top of the node: a bend of one road, or a crossing.
    if found.beyond_edge_m <= 0.0 && best.beyond_edge_m <= 0.0 {
        if ring.neighbours(found.segment, best.segment) {
            return found.centre_distance_m < best.centre_distance_m;
        }
        return found.road_height_m < best.road_height_m;
    }
    found.beyond_edge_m < best.beyond_edge_m
}

#[cfg(test)]
mod tests;
