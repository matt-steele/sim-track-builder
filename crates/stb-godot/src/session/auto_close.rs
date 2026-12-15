//! Auto-close in the session (T-014): closing an open layout whose ends are too far
//! apart by appending a corner, a straight and a corner, as one undo step.

use super::{Session, describe_error};

impl Session {
    /// True when the layout is open, so the Auto-close button has something to do.
    #[must_use]
    pub fn can_auto_close(&self) -> bool {
        self.editor.can_auto_close()
    }

    /// Closes the layout, adding the elements that join its ends when needed.
    ///
    /// # Errors
    /// The reason, as text for the UI, when no closing path is found.
    pub fn auto_close(&mut self) -> Result<(), String> {
        let now = self.now();
        self.editor.auto_close(now).map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
