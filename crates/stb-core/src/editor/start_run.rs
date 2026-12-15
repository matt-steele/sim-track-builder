//! The straight the start line slides along (T-073 follow-up). A straight road is often
//! built from several consecutive straight elements; the start line, grid and pit boxes
//! treat that whole run as one straight, so the line can slide along all of it and export
//! fits the markers to its combined length.
//!
//! A run is a maximal stretch of neighbouring straight elements around the chosen one. It
//! does not wrap past the end of the list, so a run split by the lap origin counts as two.

use std::ops::RangeInclusive;

use super::document::Document;
use super::state::Editor;
use crate::layout::ElementSpec;

impl Document {
    /// Indices of the run of consecutive straights around the chosen start/finish element,
    /// first to last, or `None` for automatic placement.
    #[must_use]
    pub fn start_run(&self) -> Option<RangeInclusive<usize>> {
        let chosen = self.start_element()?;
        Some(straight_run(&self.track.elements, chosen))
    }

    /// Indices of the run of consecutive straights around element `index` (just `index`
    /// when it is not a straight), whether or not a start/finish is chosen.
    #[must_use]
    pub fn run_around(&self, index: usize) -> RangeInclusive<usize> {
        match self.track.elements.get(index) {
            Some(ElementSpec::Straight(_)) => straight_run(&self.track.elements, index),
            _ => index..=index,
        }
    }

    /// Whether the element at `index` is part of the chosen start/finish straight.
    #[must_use]
    pub fn in_start_run(&self, index: usize) -> bool {
        self.start_run().is_some_and(|run| run.contains(&index))
    }
}

/// The run of consecutive straights holding the straight at `at`.
pub(super) fn straight_run(elements: &[ElementSpec], at: usize) -> RangeInclusive<usize> {
    let is_straight = |i: usize| matches!(elements.get(i), Some(ElementSpec::Straight(_)));
    // Walk outwards while the neighbours are straights too.
    let mut first = at;
    while first > 0 && is_straight(first - 1) {
        first -= 1;
    }
    let mut last = at;
    while is_straight(last + 1) {
        last += 1;
    }
    first..=last
}

impl Editor {
    /// Where the chosen start/finish straight lies on the lap, as `(lap distance of its
    /// start, its length)` in metres, with every element of its run counted. `None` for
    /// automatic placement.
    #[must_use]
    pub fn start_straight(&self) -> Option<(f64, f64)> {
        let run = self.document().start_run()?;
        let layout = self.layout();
        let start = *layout.element_starts.get(*run.start())?;
        let length = run.map(|i| layout.element_length_m(i)).sum();
        Some((start, length))
    }
}

#[cfg(test)]
mod tests;
