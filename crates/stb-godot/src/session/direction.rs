//! The driving direction in the session: reversing it (Matt's direction request), and
//! marking the layout point-to-point. The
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

    /// Marks the layout point-to-point (an A-to-B track, T-071) or back to a lap layout.
    /// Turning it on opens a closed circuit first, in the same undo step.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn set_point_to_point(&mut self, on: bool) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_point_to_point(on, now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
