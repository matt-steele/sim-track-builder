//! Bridges where the road crosses over itself (T-129).
//!
//! The ground is one height per plan point, so where the road passes over another
//! stretch of itself it cannot meet both. A stretch that passes at least
//! [`OVERPASS_CLEARANCE_M`] over another, near enough to it to matter, is a bridge
//! deck: the ground ignores it (the lower road and everything else shape the ground
//! there), and under it the ground stays at least that clearance below the deck. The
//! road either side of the deck is an ordinary road again, so the ground meets it, and
//! the embankment it stands on falls away under the bridge's ends.
//!
//! The 3D preview's conform step and the export's land both read the same
//! [`Overpasses`], so the two agree on where the bridges are.

use super::blend::{DEFAULT_MAX_SLOPE, DEFAULT_SHOULDER_M};
use super::conform::RoadSample;

/// Least height of a deck over the road under it for the deck to be a bridge, and
/// the least room the ground leaves under a deck, metres. More than twice the ground
/// check's largest step (1 m), so where the ground drops away under a deck's open
/// edge it is clearly another level, not a step a wheel could catch on.
pub const OVERPASS_CLEARANCE_M: f64 = 3.0;
/// Ground kept clear beyond the lower road's edge before a deck's embankment may start
/// falling towards it, metres (the blend's shoulder).
pub const SPAN_SHOULDER_M: f64 = DEFAULT_SHOULDER_M;
/// Grade of the fall from a deck's ends down towards the lower road (rise over run),
/// which sets how far past the lower road a deck stands clear.
pub const SPAN_SLOPE: f64 = DEFAULT_MAX_SLOPE;
/// Longest a deck's clear stretch reaches past the lower road's edge, metres.
pub const MAX_SPAN_REACH_M: f64 = 60.0;
/// Two places on the road count as different stretches only when they are further
/// apart along the road than this many times the plan distance between them that
/// matters (a road needs at least a half turn to come back over itself).
pub const SAME_STRETCH_FACTOR: f64 = 3.0;
/// How far along the deck from a crossing it may stand clear, as a multiple of its
/// reach in plan: an oblique crossing (down to 30 degrees) needs more road than a
/// square one to get as far from the lower road.
pub const SPAN_ALONG_FACTOR: f64 = 2.0;

/// Which samples of a road are bridge decks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Overpasses {
    /// Per distinct sample (a closed loop's repeated last sample left out), whether it
    /// is on a deck that stands clear of the ground.
    clear: Vec<bool>,
    /// Per sample, how far it stands over the lower road it passes (the one it stands
    /// clear furthest from), metres; zero where there is none (T-220).
    under: Vec<f64>,
    /// Per sample, the plan gap between its footprint and that lower road's, metres;
    /// negative where they overlap (T-220).
    gap: Vec<f64>,
    /// Whether the road is a closed loop.
    closed: bool,
}

/// A run of samples with the same flag: its first sample and how many there are
/// (on a closed loop a run may wrap past the last sample).
pub type Run = (usize, usize);

impl Overpasses {
    /// The decks of the road `samples` (consecutive samples form segments; a closed
    /// loop repeats its first sample at the end).
    #[must_use]
    pub fn find(samples: &[RoadSample]) -> Self {
        // Step 1: the distinct samples and how far along the road each lies.
        let closed =
            samples.len() > 2 && samples[0].position == samples[samples.len() - 1].position;
        let count = if closed {
            samples.len() - 1
        } else {
            samples.len()
        };
        let along = distances_along(samples);
        let lap = if closed { along[count] } else { f64::INFINITY };
        // A road that never climbs the clearance cannot pass over itself.
        let (low, high) = samples
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), s| {
                (l.min(s.position.y), h.max(s.position.y))
            });
        if high - low < OVERPASS_CLEARANCE_M {
            return Self {
                clear: vec![false; count],
                under: vec![0.0; count],
                gap: vec![0.0; count],
                closed,
            };
        }
        // Step 2: how each sample passes the road under it, and which are the decks.
        let passes = passes_of(samples, &along, lap);
        let clear = clear_samples(&passes, &along, lap);
        let under = passes
            .iter()
            .map(|p| p.0.map_or(0.0, |p| p.below_m))
            .collect();
        let gap = passes
            .iter()
            .map(|p| p.0.map_or(0.0, |p| p.gap_m))
            .collect();
        Self {
            clear,
            under,
            gap,
            closed,
        }
    }

    /// How far sample `i` stands over the lower road it passes, metres; zero where it
    /// passes none (a closed loop's repeated last sample is its first).
    #[must_use]
    pub fn under_m(&self, i: usize) -> f64 {
        Self::wrapped(&self.under, self.closed, i)
    }

    /// The plan gap between sample `i`'s footprint and that lower road's, metres:
    /// negative where they overlap, zero where it passes none.
    #[must_use]
    pub fn gap_m(&self, i: usize) -> f64 {
        Self::wrapped(&self.gap, self.closed, i)
    }

    /// Entry `i` of `values`, one per distinct sample, wrapped on a closed loop and
    /// held at the last on an open road; zero when empty.
    fn wrapped(values: &[f64], closed: bool, i: usize) -> f64 {
        let n = values.len();
        if n == 0 {
            return 0.0;
        }
        values[if closed { i % n } else { i.min(n - 1) }]
    }

    /// Whether any sample is on a deck.
    #[must_use]
    pub fn any(&self) -> bool {
        self.clear.iter().any(|&c| c)
    }

    /// Whether sample `i` is on a deck (a closed loop's repeated last sample is its first).
    #[must_use]
    pub fn is_clear(&self, i: usize) -> bool {
        let n = self.clear.len();
        n > 0 && self.clear[if self.closed { i % n } else { i.min(n - 1) }]
    }

    /// Whether the segment from sample `k` to the next is part of a bridge: either end
    /// on a deck (so the segments onto a deck, under which the embankment falls away,
    /// count too).
    #[must_use]
    pub fn segment_clear(&self, k: usize) -> bool {
        self.is_clear(k) || self.is_clear(k + 1)
    }

    /// The runs of samples on the ground (`false`) or on decks (`true`), in road order.
    /// On a closed loop that has decks, the first run starts just after a deck, so no
    /// ground run is split by the loop's start.
    #[must_use]
    pub fn runs(&self, decks: bool) -> Vec<Run> {
        // Start where a deck ends, so a run never wraps unless the loop is all one kind.
        let n = self.clear.len();
        let start = if self.closed {
            (0..n)
                .find(|&i| self.clear[(i + n - 1) % n] && !self.clear[i])
                .unwrap_or(0)
        } else {
            0
        };
        let mut runs = Vec::new();
        let mut i = 0;
        while i < n {
            let kind = self.clear[(start + i) % n];
            let first = i;
            while i < n && self.clear[(start + i) % n] == kind {
                i += 1;
            }
            if kind == decks {
                runs.push(((start + first) % n, i - first));
            }
        }
        runs
    }
}

/// How each of `samples` passes the stretches of road under it: the pass that sets its
/// reach, its height and gap, and whether the two roads overlap in plan there (the
/// crossing itself). `along` is each sample's distance along the road and `lap` the
/// loop's length (infinite for an open road).
fn passes_of(samples: &[RoadSample], along: &[f64], lap: f64) -> Vec<(Option<Pass>, bool)> {
    let cells = Cells::new(samples);
    // A closed loop's repeated last sample is not distinct.
    let count = if lap.is_finite() {
        samples.len() - 1
    } else {
        samples.len()
    };
    (0..count)
        .map(|i| {
            cells
                .near(&samples[i])
                .filter_map(|segment| passes_under(samples, along, lap, i, segment))
                .fold((None, false), |(best, over), pass| {
                    (
                        Some(best.map_or(pass, |b: Pass| b.merge(pass))),
                        over || pass.over,
                    )
                })
        })
        .collect()
}

/// Which samples are decks, given how each `passes` the road under it: a deck is a
/// sample within its reach (along the road) of a crossing, so two hairpin legs side by
/// side never cross, and a long leg running on beside the road after a crossing stops
/// being a deck past the crossing's reach.
fn clear_samples(passes: &[(Option<Pass>, bool)], along: &[f64], lap: f64) -> Vec<bool> {
    let crossings: Vec<f64> = (0..passes.len())
        .filter(|&i| passes[i].1)
        .map(|i| along[i])
        .collect();
    (0..passes.len())
        .map(|i| {
            passes[i].0.map(|p| p.reach_m).is_some_and(|reach| {
                crossings.iter().any(|&at| {
                    let apart = (along[i] - at).abs();
                    apart.min(lap - apart) <= SPAN_ALONG_FACTOR * reach
                })
            })
        })
        .collect()
}

/// Plan distance along `samples` to each sample from the first, metres.
fn distances_along(samples: &[RoadSample]) -> Vec<f64> {
    let mut along = Vec::with_capacity(samples.len());
    let mut total = 0.0;
    for (i, s) in samples.iter().enumerate() {
        if i > 0 {
            let p = samples[i - 1].position;
            total += (s.position.x - p.x).hypot(s.position.z - p.z);
        }
        along.push(total);
    }
    along
}

/// Another stretch of road passing under a sample.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pass {
    /// How far from the lower road, in plan, the deck stands clear, metres.
    reach_m: f64,
    /// Whether the two roads overlap in plan there (the crossing itself).
    over: bool,
    /// How far the deck stands over the lower road, metres.
    below_m: f64,
    /// The plan gap between the deck's footprint and the lower road's, metres.
    gap_m: f64,
}

impl Pass {
    /// This pass and `other` as one: the widest reach, and the height and gap of
    /// whichever lower road is nearer.
    fn merge(self, other: Self) -> Self {
        let nearer = if other.gap_m < self.gap_m {
            other
        } else {
            self
        };
        Self {
            reach_m: self.reach_m.max(other.reach_m),
            ..nearer
        }
    }
}

/// Whether segment `segment` (samples `segment` and the next) is another stretch of
/// road passing at least [`OVERPASS_CLEARANCE_M`] under sample `i`, close enough in
/// plan that the ground there must follow it (`None` if not). `along` is each
/// sample's distance along the road and `lap` the loop's length (infinite for an open road).
fn passes_under(
    samples: &[RoadSample],
    along: &[f64],
    lap: f64,
    i: usize,
    segment: usize,
) -> Option<Pass> {
    // Step 1: the closest point of the segment's centre line, and the height there.
    let (deck, a, b) = (&samples[i], &samples[segment], &samples[segment + 1]);
    let (t, plan_m) = closest(deck, a, b);
    let below_m = deck.position.y - (a.position.y + (b.position.y - a.position.y) * t);
    if below_m < OVERPASS_CLEARANCE_M {
        return None;
    }
    // Step 2: near enough that the lower road's ground and the fall to it lie under the deck.
    let fall_m = (SPAN_SHOULDER_M + below_m / SPAN_SLOPE).min(MAX_SPAN_REACH_M);
    let overlap_m = deck.half_width_m + a.half_width_m.max(b.half_width_m);
    let reach_m = overlap_m + fall_m;
    if plan_m > reach_m {
        return None;
    }
    // Step 3: and far enough along the road that it is not the deck's own approach.
    let at = along[segment] + (along[segment + 1] - along[segment]) * t;
    let apart = (along[i] - at).abs();
    // Step 4: over it if the sample, or the deck's segment on to the next sample,
    // comes closer than both half-widths (samples far apart can step right over a
    // narrow road, the sample on each side being near it but not over it).
    let next = samples.get(i + 1).unwrap_or(deck);
    let over = plan_m.min(segments_apart(deck, next, a, b)) < overlap_m;
    let gap_m = plan_m - deck.half_width_m - a.half_width_m.max(b.half_width_m);
    (apart.min(lap - apart) > SAME_STRETCH_FACTOR * reach_m).then_some(Pass {
        reach_m,
        over,
        below_m,
        gap_m,
    })
}

/// The plan distance between the segments `p`-`q` and `a`-`b`, metres: zero where they
/// cross, otherwise the least distance from an end of one to the other.
fn segments_apart(p: &RoadSample, q: &RoadSample, a: &RoadSample, b: &RoadSample) -> f64 {
    // Each segment's ends on opposite sides of the other's line: they cross.
    let side = |o: &RoadSample, e: &RoadSample, x: &RoadSample| {
        (e.position.x - o.position.x) * (x.position.z - o.position.z)
            - (e.position.z - o.position.z) * (x.position.x - o.position.x)
    };
    if side(p, q, a) * side(p, q, b) < 0.0 && side(a, b, p) * side(a, b, q) < 0.0 {
        return 0.0;
    }
    [
        closest(p, a, b).1,
        closest(q, a, b).1,
        closest(a, p, q).1,
        closest(b, p, q).1,
    ]
    .into_iter()
    .fold(f64::INFINITY, f64::min)
}

/// How far along the segment from `a` to `b` (0 to 1) lies the point closest in plan
/// to `p`, and the plan distance to it, metres.
fn closest(p: &RoadSample, a: &RoadSample, b: &RoadSample) -> (f64, f64) {
    let (dx, dz) = (b.position.x - a.position.x, b.position.z - a.position.z);
    let len2 = dx * dx + dz * dz;
    let t = if len2 > 0.0 {
        (((p.position.x - a.position.x) * dx + (p.position.z - a.position.z) * dz) / len2)
            .clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (cx, cz) = (a.position.x + dx * t, a.position.z + dz * t);
    (t, (p.position.x - cx).hypot(p.position.z - cz))
}

mod cells;
use cells::Cells;

#[cfg(test)]
mod tests;
