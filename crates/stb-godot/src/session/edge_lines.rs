//! The track's white edge line setting as the UI sees and edits it (T-231).

use super::{Session, describe_error};

impl Session {
    /// Whether the white edge line is painted along the road's edges.
    #[must_use]
    pub fn edge_lines(&self) -> bool {
        self.editor.document().edge_lines()
    }

    /// Turns the white edge line on or off, as one undo step.
    ///
    /// # Errors
    /// The edit's refusal, as text; nothing changes then.
    pub fn set_edge_lines(&mut self, on: bool) -> Result<(), String> {
        let now = self.now();
        self.editor.set_edge_lines(on, now).map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
