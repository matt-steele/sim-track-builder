//! Choosing which samples become markers.

use super::{FitSpec, GroundProfile, MIN_MARKER_GAP_M};
use crate::surface::{Ends, MonotoneCubic};

/// Most rounds of adding markers; each round adds one per stretch that strays, so a
/// profile needing more than this many is not going to be matched by a few markers anyway.
const MAX_ROUNDS: usize = 64;

/// The sample index nearest distance `s` metres along, for samples `spacing_m` apart
/// (on a circuit, wrapping round past the last sample to the first; otherwise kept
/// inside `count` samples).
pub(super) fn index_of(s: f64, spacing_m: f64, count: usize, closed: bool) -> usize {
    let nearest = (s / spacing_m).round().max(0.0) as usize;
    if closed {
        nearest % count
    } else {
        nearest.min(count - 1)
    }
}

/// The sample indices to make markers: the two ends (or two opposite points on a
/// circuit), every pinned index, then wherever the curve through the markers so far
/// strays from `profile` by more than the band, then a marker in the middle of any gap
/// wider than the spec allows.
#[must_use]
pub fn select_markers(
    profile: &[f64],
    ground: &GroundProfile<'_>,
    pins: &[(usize, f64)],
    spec: &FitSpec,
) -> Vec<usize> {
    let n = profile.len();
    let spacing = ground.spacing_m();
    // Start from the ends, and the user's own markers.
    let mut chosen = vec![false; n];
    if ground.closed {
        (chosen[0], chosen[n / 2]) = (true, true);
    } else {
        (chosen[0], chosen[n - 1]) = (true, true);
    }
    for &(i, _) in pins {
        chosen[i] = true;
    }
    let ends = if ground.closed {
        Ends::Periodic {
            period: ground.length_m,
        }
    } else {
        Ends::Clamped
    };
    // Add the worst sample of each stretch that strays, until none does.
    for _ in 0..MAX_ROUNDS {
        let curve = curve_through(profile, &chosen, spacing, ends);
        let added = add_strays(profile, &mut chosen, &curve, spacing, spec);
        if !added {
            break;
        }
    }
    fill_gaps(&mut chosen, spacing, spec.max_gap_m, ground.closed);
    chosen
        .iter()
        .enumerate()
        .filter_map(|(i, c)| c.then_some(i))
        .collect()
}

/// The curve through the chosen samples.
fn curve_through(profile: &[f64], chosen: &[bool], spacing: f64, ends: Ends) -> MonotoneCubic {
    let knots: Vec<(f64, f64)> = chosen
        .iter()
        .enumerate()
        .filter(|(_, c)| **c)
        .map(|(i, _)| (i as f64 * spacing, profile[i]))
        .collect();
    // The chosen samples are distinct, finite and inside the lap, so this cannot fail.
    MonotoneCubic::new(&knots, ends).expect("chosen samples make a valid curve")
}

/// Chooses the worst sample between each pair of chosen neighbours when it strays more than
/// the band, keeping markers at least the minimum gap apart; returns whether any was added.
fn add_strays(
    profile: &[f64],
    chosen: &mut [bool],
    curve: &MonotoneCubic,
    spacing: f64,
    spec: &FitSpec,
) -> bool {
    let n = profile.len();
    let min_samples = (MIN_MARKER_GAP_M / spacing).ceil().max(1.0) as usize;
    let mut added = false;
    // Walk the stretches between chosen samples (a circuit's last runs on to the first).
    let marks: Vec<usize> = (0..n).filter(|&i| chosen[i]).collect();
    for (k, &from) in marks.iter().enumerate() {
        let to = marks.get(k + 1).copied().unwrap_or(n);
        // The worst sample that is far enough from both neighbours to hold a marker.
        let worst = (from + min_samples..to.saturating_sub(min_samples).max(from))
            .map(|i| (i, (curve.value(i as f64 * spacing) - profile[i]).abs()))
            .max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, dev)) = worst
            && dev > spec.band_m
        {
            chosen[i] = true;
            added = true;
        }
    }
    added
}

/// Marks the middle sample of every stretch between chosen samples longer than `max_gap_m`,
/// repeating until none is (a circuit's stretch past the last sample wraps to the first).
fn fill_gaps(chosen: &mut [bool], spacing: f64, max_gap_m: f64, closed: bool) {
    let n = chosen.len();
    let max_samples = (max_gap_m / spacing).floor().max(1.0) as usize;
    loop {
        let marks: Vec<usize> = (0..n).filter(|&i| chosen[i]).collect();
        let mut added = false;
        for (k, &from) in marks.iter().enumerate() {
            let next = marks.get(k + 1).copied();
            // The open section ends at its last sample; a circuit wraps to its first.
            let Some(to) = next.or(closed.then_some(n)) else {
                continue;
            };
            if to - from > max_samples {
                chosen[(from + (to - from) / 2) % n] = true;
                added = true;
            }
        }
        if !added {
            return;
        }
    }
}
