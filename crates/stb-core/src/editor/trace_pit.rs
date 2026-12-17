//! Keeping the pit lane with the start line after a trace (T-199). A trace replaces the
//! layout, so the old pit lane goes; but the automatic start line and grid land on the
//! new layout's longest run of straights. A traced track that had a pit lane gets a fresh
//! one beside that same run, so the start line, the grid and the pits share one straight.
//! The lane is built as a new one is ([`super::Document::new_pit_lane`]); its fine
//! settings are not carried over, because they were fitted to the old road.

use super::state::{Editor, Placement};
use super::trace::PitOutcome;
use crate::layout::ElementSpec;

/// History key of the trace and its pit lane, so both are one undo step.
pub(super) const TRACE_KEY: &str = "trace-fit";

impl Editor {
    /// The main element a pit lane should stand beside so it shares the start line's
    /// straight: the longest straight of the automatic start run, else of the whole
    /// layout when there is no run (an open section). `None` with no straight at all.
    #[must_use]
    pub(super) fn pit_home_element(&self) -> Option<usize> {
        let layout = self.layout();
        let elements = &self.document().track().elements;
        // Step 1: the candidates are the start run's elements, or every element.
        let candidates: Vec<usize> = match self.auto_start_run() {
            Some(run) => run.indices().collect(),
            None => (0..elements.len()).collect(),
        };
        // Step 2: the longest straight among them.
        candidates
            .into_iter()
            .filter(|&i| matches!(elements[i], ElementSpec::Straight(_)))
            .max_by(|&a, &b| {
                layout
                    .element_length_m(a)
                    .total_cmp(&layout.element_length_m(b))
            })
    }

    /// Adds a pit lane beside the start straight, merging with the trace's undo step.
    /// Says what happened: [`PitOutcome::Dropped`] when no straight can hold a lane.
    pub(super) fn rebuild_pit_at_start(&mut self, now_ms: u64) -> PitOutcome {
        let Some(index) = self.pit_home_element() else {
            return PitOutcome::Dropped;
        };
        let Ok(spec) = self.document().new_pit_lane(index, self.layout()) else {
            return PitOutcome::Dropped;
        };
        let placed = self.apply_placed(Placement::AsEdited, Some(TRACE_KEY), now_ms, |d| {
            d.put_pit_lane(spec).map(|()| None)
        });
        if placed.is_ok() {
            PitOutcome::Replaced
        } else {
            PitOutcome::Dropped
        }
    }
}

#[cfg(test)]
mod tests;
