//! The automatic start/finish (T-157). With no straight chosen, a closed circuit's start
//! line goes on its longest run of straights and gentle kinks (see `runs`), where the
//! most grid slots fit, with the spare room shared evenly before and after.
//!
//! The run is picked by length alone, never by how many slots are wanted, so changing
//! the grid size or editing anything that leaves the runs alone keeps the start/finish
//! on the same straight. Only a layout whose runs are all too short for one slot and one
//! box falls back to the straightest stretch of the lap (`scene::fit_markers_at`).

use super::runs::{Run, kink_deg, runs};
use super::state::Editor;
use crate::scene::{StraightFit, fit_on_straight};

/// Runs within this many metres of each other's length count as equally long, so float
/// noise in element lengths never moves the automatic start between twin straights.
const RUN_TIE_M: f64 = 0.01;

impl Editor {
    /// The run the automatic start/finish uses: on a closed circuit with no straight
    /// chosen, the longest run; of runs as long, the one whose kinks turn least, then the
    /// first. `None` on an open section, with a straight chosen, or with no run at all.
    #[must_use]
    pub fn auto_start_run(&self) -> Option<Run> {
        let doc = self.document();
        if !self.layout().closed || doc.start_element().is_some() {
            return None;
        }
        // Score each run by its length and its kinks' turn.
        let elements = &doc.track().elements;
        let scored = runs(elements, true).into_iter().filter_map(|run| {
            let (_, length) = self.run_span(run)?;
            let bend: f64 = run.indices().filter_map(|i| kink_deg(&elements[i])).sum();
            Some((run, length, bend))
        });
        best_run(scored)
    }

    /// Where the automatic start line goes, as its lap distance and the markers that fit
    /// round it on [`Self::auto_start_run`]. `None` when there is no such run or it is
    /// too short for one slot and one box.
    #[must_use]
    pub fn auto_start_fit(&self) -> Option<(f64, StraightFit)> {
        let run = self.auto_start_run()?;
        let (_, length) = self.run_span(run)?;
        let doc = self.document();
        let fit = fit_on_straight(length, None, self.start_wanted(), &doc.grid().shape).ok()?;
        Some((self.on_run(run, fit.line_m), fit))
    }
}

/// The best of `scored` runs, each given as `(run, length in metres, degrees its kinks
/// turn)`: the longest; of runs as long (within [`RUN_TIE_M`]), the one that bends least;
/// then the first.
fn best_run(scored: impl Iterator<Item = (Run, f64, f64)>) -> Option<Run> {
    // A run replaces the best so far only when clearly longer, or as long and straighter.
    let best = scored.fold(None, |best: Option<(Run, f64, f64)>, next| match best {
        Some(b) if next.1 > b.1 + RUN_TIE_M => Some(next),
        Some(b) if next.1 >= b.1 - RUN_TIE_M && next.2 < b.2 => Some(next),
        Some(b) => Some(b),
        None => Some(next),
    });
    best.map(|(run, _, _)| run)
}

#[cfg(test)]
mod tests;
