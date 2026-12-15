//! The pit lane and the start line (B-08): a warning when moving "Start/finish here"
//! leaves the pit lane far from the start, and moving the lane to the start line.

use stb_core::editor::PIT_FAR_M;

use super::{Session, describe_error};

impl Session {
    /// A sentence for the Track card when the pit lane is farther than [`PIT_FAR_M`] from
    /// the start line the user chose, or `None` when it is near or there is nothing to compare.
    /// The distance is written in metres; the UI converts it to the user's units.
    #[must_use]
    pub fn pit_start_warning(&self) -> Option<String> {
        let gap = self.editor.pit_distance_from_start()?;
        (gap > PIT_FAR_M).then(|| format!("Pit lane is {gap:.0} m from the start line."))
    }

    /// Moves the pit lane along the track so it sits at the chosen start line (one undo step).
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn move_pit_to_start(&mut self) -> Result<(), String> {
        let now = self.now();
        self.editor.move_pit_to_start(now).map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
