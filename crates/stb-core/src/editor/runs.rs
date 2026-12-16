//! The straights a start line can slide along (T-073, T-156). A real start straight is
//! often built from several straight elements, joined by gentle kinks, as on Laguna
//! Seca's front straight. The start line, grid and pit boxes treat such a stretch as one
//! straight, a *run*: straight elements and the kinks between them, starting and ending
//! on a straight.
//!
//! A kink is a corner that turns at most [`KINK_MAX_DEG`]. The kinks in one run turn at
//! most [`GRID_MAX_BEND_DEG`] together, so the export's check on how much the road bends
//! under the grid always passes; a stretch that turns more is split at its sharpest kink.
//! On a closed circuit a run may wrap past the last element onto the first.
//!
//! Runs are a fixed split of the element list, so every element of a run finds the same
//! run, whichever of them the user picks.

use std::ops::RangeInclusive;

use crate::layout::ElementSpec;
use crate::scene::GRID_MAX_BEND_DEG;
pub use crate::scene::KINK_MAX_DEG;

/// A run of straights and kinks: `count` elements from `first`, wrapping past the last
/// of `total` elements onto the first on a closed circuit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Run {
    /// Index of the first element, always a straight.
    pub first: usize,
    /// How many elements the run holds, at least one.
    pub count: usize,
    /// How many elements the layout has.
    pub total: usize,
}

impl Run {
    /// A run of the single element at `index`, of `total`.
    #[must_use]
    pub fn single(index: usize, total: usize) -> Self {
        Self {
            first: index,
            count: 1,
            total,
        }
    }

    /// Element indices in driving order, first to last.
    pub fn indices(self) -> impl Iterator<Item = usize> {
        (0..self.count).map(move |k| (self.first + k) % self.total.max(1))
    }

    /// Index of the last element.
    #[must_use]
    pub fn last(self) -> usize {
        (self.first + self.count - 1) % self.total.max(1)
    }

    /// Whether the run holds element `index`.
    #[must_use]
    pub fn contains(self, index: usize) -> bool {
        index < self.total && (index + self.total - self.first) % self.total < self.count
    }
}

/// Degrees a kink turns, or `None` for a straight or a corner too sharp to be a kink.
#[must_use]
pub fn kink_deg(element: &ElementSpec) -> Option<f64> {
    match element {
        ElementSpec::Corner(c) if c.turn_deg.is_finite() && c.turn_deg.abs() <= KINK_MAX_DEG => {
            Some(c.turn_deg.abs())
        }
        _ => None,
    }
}

/// Whether `element` is a straight.
fn is_straight(element: &ElementSpec) -> bool {
    matches!(element, ElementSpec::Straight(_))
}

/// Every run in `elements`, in order. A `closed` circuit's runs may wrap past the end.
#[must_use]
pub fn runs(elements: &[ElementSpec], closed: bool) -> Vec<Run> {
    let total = elements.len();
    let joins = |i: usize| is_straight(&elements[i]) || kink_deg(&elements[i]).is_some();
    // Step 1: on a circuit, begin scanning just after an element no run can cross, so a
    // stretch over the lap origin is seen whole. A loop of only straights and kinks bends
    // too much to be one run, so it is opened just after its sharpest kink instead.
    let origin = if closed {
        (0..total)
            .find(|&i| !joins(i))
            .or_else(|| sharpest_kink(elements))
            .map_or(0, |i| i + 1)
    } else {
        0
    };
    // Step 2: walk once round, collecting each stretch of straights and kinks.
    let mut out = Vec::new();
    let mut k = 0;
    while k < total {
        let at = (origin + k) % total;
        if !is_straight(&elements[at]) {
            k += 1;
            continue;
        }
        let mut len = 1;
        let mut straight_len = 1;
        while k + len < total && joins((at + len) % total) {
            len += 1;
            if is_straight(&elements[(at + len - 1) % total]) {
                straight_len = len;
            }
        }
        // Step 3: drop kinks after the last straight, and split a stretch that bends too much.
        split(
            elements,
            Run {
                first: at,
                count: straight_len,
                total,
            },
            &mut out,
        );
        k += len;
    }
    out
}

/// Index of the sharpest kink in `elements` (the first, on a tie), or `None` with none.
fn sharpest_kink(elements: &[ElementSpec]) -> Option<usize> {
    elements
        .iter()
        .enumerate()
        .filter_map(|(i, e)| Some((i, kink_deg(e)?)))
        .fold(None, |best: Option<(usize, f64)>, (i, deg)| match best {
            Some((_, most)) if most >= deg => best,
            _ => Some((i, deg)),
        })
        .map(|(i, _)| i)
}

/// Adds `run` to `out`, split at its sharpest kink (repeatedly) while its kinks turn more
/// than [`GRID_MAX_BEND_DEG`] together. Each part is trimmed to start and end on a straight.
fn split(elements: &[ElementSpec], run: Run, out: &mut Vec<Run>) {
    // Find the run's kinks and the sharpest of them (the first, on a tie).
    let kinks: Vec<(usize, f64)> = (0..run.count)
        .filter_map(|k| Some((k, kink_deg(&elements[(run.first + k) % run.total])?)))
        .collect();
    let bend: f64 = kinks.iter().map(|(_, deg)| deg).sum();
    let sharpest = kinks
        .iter()
        .fold(None, |best: Option<(usize, f64)>, &(k, deg)| match best {
            Some((_, most)) if most >= deg => best,
            _ => Some((k, deg)),
        });
    let Some((cut, _)) = sharpest.filter(|_| bend > GRID_MAX_BEND_DEG) else {
        out.push(run);
        return;
    };
    // Both sides of the cut, each without the kinks next to it.
    for (from, to) in [(0, cut), (cut + 1, run.count)] {
        let straight = |k: &usize| is_straight(&elements[(run.first + k) % run.total]);
        let Some(first) = (from..to).find(straight) else {
            continue;
        };
        let last = (from..to).rev().find(straight).unwrap_or(first);
        let part = Run {
            first: (run.first + first) % run.total,
            count: last - first + 1,
            total: run.total,
        };
        split(elements, part, out);
    }
}

/// The run holding element `index`, or that element alone when no run holds it (a sharp
/// corner, or a kink between two runs).
#[must_use]
pub fn run_holding(elements: &[ElementSpec], closed: bool, index: usize) -> Run {
    runs(elements, closed)
        .into_iter()
        .find(|run| run.contains(index))
        .unwrap_or_else(|| Run::single(index, elements.len()))
}

/// The plain straights (no kinks, no wrap) around the straight at `at`, first to last.
/// The start line's saved distance counts from the first of them, as it did before runs
/// took in kinks, so older saves keep their line where it was.
#[must_use]
pub fn plain_run(elements: &[ElementSpec], at: usize) -> RangeInclusive<usize> {
    let straight = |i: usize| elements.get(i).is_some_and(is_straight);
    // Walk outwards while the neighbours are straights too.
    let mut first = at;
    while first > 0 && straight(first - 1) {
        first -= 1;
    }
    let mut last = at;
    while straight(last + 1) {
        last += 1;
    }
    first..=last
}

#[cfg(test)]
mod tests;
