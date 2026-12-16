//! The straight the start line slides along (T-073 follow-up, T-156). A straight road is
//! often built from several straight elements, sometimes joined by gentle kinks; the
//! start line, grid and pit boxes treat that whole run as one straight (see `runs`), so
//! the line can slide along all of it and export fits the markers to its combined length.

use super::document::Document;
use super::runs::{Run, plain_run, run_holding};
use super::state::Editor;
use crate::scene::{LANE_ROAD_BOXES, MarkerLayout};

/// A place up to this far before a run's start, metres, is rounding noise at the start,
/// not a place round the lap.
const RUN_WRAP_SLACK_M: f64 = 1e-6;

impl Document {
    /// The run of straights and kinks around the chosen start/finish element, or `None`
    /// for automatic placement.
    #[must_use]
    pub fn start_run(&self) -> Option<Run> {
        let chosen = self.start_element()?;
        Some(self.run_around(chosen))
    }

    /// The run of straights and kinks holding element `index` (just `index` when no run
    /// holds it, as for a sharp corner), whether or not a start/finish is chosen.
    #[must_use]
    pub fn run_around(&self, index: usize) -> Run {
        run_holding(&self.track.elements, self.track.closed, index)
    }

    /// Whether the element at `index` is part of the chosen start/finish straight.
    #[must_use]
    pub fn in_start_run(&self, index: usize) -> bool {
        self.start_run().is_some_and(|run| run.contains(index))
    }
}

impl Editor {
    /// The grid slots and pit boxes the start straight must hold: the design's, but only
    /// one pit box when a pit lane holds the boxes, as the export's own check counts them.
    #[must_use]
    pub fn start_wanted(&self) -> MarkerLayout {
        let doc = self.document();
        let wanted = doc.wanted_markers();
        MarkerLayout {
            pit_boxes: if doc.pit_lane().is_some() {
                LANE_ROAD_BOXES
            } else {
                wanted.pit_boxes
            },
            ..wanted
        }
    }

    /// Where `run` lies on the lap, as `(lap distance of its start, its length)` in metres,
    /// with every element of it counted.
    #[must_use]
    pub fn run_span(&self, run: Run) -> Option<(f64, f64)> {
        let layout = self.layout();
        let start = *layout.element_starts.get(run.first)?;
        let length = run.indices().map(|i| layout.element_length_m(i)).sum();
        Some((start, length))
    }

    /// Where the chosen start/finish straight lies on the lap, as `(lap distance of its
    /// start, its length)` in metres, with every element of its run counted. `None` for
    /// automatic placement.
    #[must_use]
    pub fn start_straight(&self) -> Option<(f64, f64)> {
        self.run_span(self.document().start_run()?)
    }

    /// Lap distance the saved start line distance counts from when element `chosen` is the
    /// start/finish: the start of the plain straights round it (see `runs::plain_run`).
    #[must_use]
    pub fn line_anchor_s(&self, chosen: usize) -> f64 {
        let first = *plain_run(&self.document().track.elements, chosen).start();
        self.layout()
            .element_starts
            .get(first)
            .copied()
            .unwrap_or(0.0)
    }

    /// Where the user put the start line, metres along the chosen run, or `None` with no
    /// line placed or no start/finish chosen.
    #[must_use]
    pub fn start_line_on_run(&self) -> Option<f64> {
        let doc = self.document();
        let (chosen, line_m) = (doc.start_element()?, doc.start_line_m()?);
        Some(self.along_run(doc.start_run()?, self.line_anchor_s(chosen) + line_m))
    }

    /// The saved line distance for a line `along` metres into `run` with element `chosen`
    /// as the start/finish: the inverse of [`Self::start_line_on_run`].
    #[must_use]
    pub fn saved_line_m(&self, run: Run, chosen: usize, along: f64) -> f64 {
        along - self.along_run(run, self.line_anchor_s(chosen))
    }

    /// Metres along `run` to lap distance `s`, counted round the lap on a circuit (a run
    /// may wrap past the lap's end).
    #[must_use]
    pub fn along_run(&self, run: Run, s: f64) -> f64 {
        let layout = self.layout();
        let start = layout.element_starts.get(run.first).copied().unwrap_or(0.0);
        // Only a place clearly before the run's start is round the lap: rounding a hair
        // below the start must stay at 0, not jump to the far end.
        let along = s - start;
        if layout.closed && along < -RUN_WRAP_SLACK_M {
            along + layout.length_m
        } else {
            along
        }
    }

    /// Lap distance `along` metres into `run`, wrapped onto one lap on a circuit.
    #[must_use]
    pub fn on_run(&self, run: Run, along: f64) -> f64 {
        let layout = self.layout();
        let s = layout.element_starts.get(run.first).copied().unwrap_or(0.0) + along;
        if layout.closed {
            s.rem_euclid(layout.length_m)
        } else {
            s
        }
    }
}

#[cfg(test)]
mod tests;
