//! The driving direction in the session: reversing it (Matt's direction request). The
//! map draws the direction arrows itself from the centreline, which runs in driving order.

use super::{Session, describe_error};

impl Session {
    /// Reverses the driving direction; the road stays where it is. One undo step.
    ///
    /// # Errors
    /// The reason, as text for the UI (for example when the track has a pit lane).
    pub fn reverse_direction(&mut self) -> Result<(), String> {
        let now = self.now();
        self.editor.reverse_direction(now).map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
