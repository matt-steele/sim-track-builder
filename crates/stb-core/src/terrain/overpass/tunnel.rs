//! Tunnels where the road passes under itself (T-192).
//!
//! Where a bridge deck stands well over another stretch of the road, that lower stretch
//! can be roofed and walled in under the deck. The ground and the deck are the bridge's
//! own (the land passes under the deck as it does for any bridge), so a tunnel adds only
//! a box round the lower road: this module finds the lower road's *covered* stretch and
//! how high the deck above each of its samples is, and `pit::structure` builds the box.

use super::{OVERPASS_CLEARANCE_M, Overpasses, Pass, RoadSample, closest};

/// How far the lower road's footprint may lie from the deck's, in plan, for the lower
/// road to be covered there, metres: the box reaches this far past the deck's edge on
/// each side.
pub const TUNNEL_MARGIN_M: f64 = 2.0;

/// What a tunnel needs of a crossing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TunnelSpec {
    /// The least height of the deck over the lower road for it to be covered, metres.
    pub min_depth_m: f64,
}

impl Overpasses {
    /// Whether any sample is in a tunnel.
    #[must_use]
    pub fn any_covered(&self) -> bool {
        self.covered.iter().any(Option::is_some)
    }

    /// The height of the deck over sample `i`, metres, when `i` is in a tunnel under it
    /// (a closed loop's repeated last sample is its first).
    #[must_use]
    pub fn covered_under_m(&self, i: usize) -> Option<f64> {
        let n = self.covered.len();
        if n == 0 {
            return None;
        }
        self.covered[if self.closed { i % n } else { i.min(n - 1) }]
    }

    /// The runs of consecutive samples in tunnels, each as its first sample and how many
    /// there are (a run may wrap past the last sample of a closed loop).
    #[must_use]
    pub fn covered_runs(&self) -> Vec<super::Run> {
        let n = self.covered.len();
        let on = |i: usize| self.covered[i % n].is_some();
        // Start just after an uncovered sample, so no run is split by the loop's start.
        let start = (0..n)
            .find(|&i| !on(i + n - 1) && on(i))
            .or_else(|| (0..n).find(|&i| !on(i)).map(|i| i + 1))
            .unwrap_or(0);
        let mut runs = Vec::new();
        let mut i = 0;
        while i < n {
            if on(start + i) {
                let first = i;
                while i < n && on(start + i) {
                    i += 1;
                }
                runs.push(((start + first) % n, i - first));
            } else {
                i += 1;
            }
        }
        runs
    }
}

/// How high the deck over each sample is where the road runs through a tunnel, given how
/// each of the road's `samples` `passes` the road under it and which are decks (`clear`).
/// A deck run standing at least `spec.min_depth_m` over its lower road covers the lower
/// road's stretch under it.
pub(super) fn cover(
    samples: &[RoadSample],
    passes: &[(Option<Pass>, bool)],
    clear: &[bool],
    (spec, closed): (&TunnelSpec, bool),
) -> Vec<Option<f64>> {
    let n = clear.len();
    let mut covered = vec![None; n];
    for run in deck_runs(clear, closed) {
        // Step 1: only a deck standing high enough over the road is built under.
        let depth = run
            .iter()
            .filter_map(|&i| passes[i].0.map(|p| p.below_m))
            .fold(0.0, f64::max);
        if depth < spec.min_depth_m {
            continue;
        }
        // Step 2: each crossing seeds the stretch it covers.
        for &i in &run {
            if let Some(pass) = passes[i].0.filter(|p| p.gap_m <= TUNNEL_MARGIN_M) {
                grow(samples, &run, pass.segment, &mut covered, closed);
            }
        }
    }
    covered
}

/// Covers the lower road from its segment `seed` outwards both ways along the road for as
/// long as its samples lie under the deck `run`.
fn grow(
    samples: &[RoadSample],
    run: &[usize],
    seed: usize,
    covered: &mut [Option<f64>],
    closed: bool,
) {
    let n = covered.len();
    // Walk from the seed's first sample back down the road, then from its second up it.
    for (start, forward) in [(seed, false), (seed + 1, true)] {
        let mut at = Some(start % n);
        for _ in 0..n {
            let Some(j) = at else { break };
            let Some(deck_m) = under(samples, run, &samples[j]) else {
                break;
            };
            covered[j] = Some(deck_m);
            at = step_from(j, forward, (n, closed));
        }
    }
}

/// The sample after (`forward`) or before `j` on a road of `n` samples: wrapping on a
/// closed loop, `None` past the ends of an open road.
fn step_from(j: usize, forward: bool, (n, closed): (usize, bool)) -> Option<usize> {
    if forward {
        (j + 1 < n).then_some(j + 1).or_else(|| closed.then_some(0))
    } else {
        j.checked_sub(1).or_else(|| closed.then_some(n - 1))
    }
}

/// The height of the deck `run` over `low`, metres, where `low` lies under it as a tunnel
/// needs: near its footprint in plan and at least [`OVERPASS_CLEARANCE_M`] below it.
fn under(samples: &[RoadSample], run: &[usize], low: &RoadSample) -> Option<f64> {
    run.windows(2).find_map(|w| {
        let (a, b) = (&samples[w[0]], &samples[w[1]]);
        let (t, plan_m) = closest(low, a, b);
        let deck_m = a.position.y + (b.position.y - a.position.y) * t;
        let gap_m = plan_m - a.half_width_m.max(b.half_width_m) - low.half_width_m;
        (gap_m <= TUNNEL_MARGIN_M && deck_m - low.position.y >= OVERPASS_CLEARANCE_M)
            .then_some(deck_m)
    })
}

/// The runs of consecutive `true` samples in `flags`, each as its sample indexes in
/// order, joining the end to the start on a closed loop.
fn deck_runs(flags: &[bool], closed: bool) -> Vec<Vec<usize>> {
    let n = flags.len();
    let mut runs: Vec<Vec<usize>> = Vec::new();
    for i in (0..n).filter(|&i| flags[i]) {
        match runs.last_mut() {
            Some(run) if run[run.len() - 1] + 1 == i => run.push(i),
            _ => runs.push(vec![i]),
        }
    }
    // The first and last runs are one when the loop closes across its start.
    if closed && runs.len() > 1 && flags[0] && flags[n - 1] {
        let first = runs.remove(0);
        if let Some(last) = runs.last_mut() {
            last.extend(first);
        }
    }
    runs
}

#[cfg(test)]
mod tests;
