//! Tracing the layout from the background photo in the session (T-147): the points the
//! user clicked on the map become a new layout of straights and corners, as one undo step.

use stb_core::layout::PlanPoint;

use super::{Session, describe_error};

/// The plan position of map point `at` (`y` flipped).
fn to_plan(at: [f64; 2]) -> PlanPoint {
    (at[0], -at[1])
}

impl Session {
    /// Replaces the layout with one fitted to the map points `clicks`, in driving order;
    /// `closed` makes a circuit of it. Returns a line saying what was made.
    ///
    /// # Errors
    /// The reason, as text for the UI, when the points cannot be fitted.
    pub fn fit_trace(&mut self, clicks: &[[f64; 2]], closed: bool) -> Result<String, String> {
        let now = self.now();
        let plan: Vec<PlanPoint> = clicks.iter().copied().map(to_plan).collect();
        self.editor
            .fit_trace(&plan, closed, now)
            .map(|report| report.summary())
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
