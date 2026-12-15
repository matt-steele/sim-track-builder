//! Whether the track has edits not yet saved (U-28). The session remembers the
//! document as it was last opened or saved and compares the current one with it, so
//! undoing back to the saved state clears the mark again.

use super::Session;

impl Session {
    /// Remembers the document as it is now as the saved state.
    pub(crate) fn mark_saved(&mut self) {
        self.saved = self.editor.document().clone();
    }

    /// True when the document differs from the one last opened or saved.
    #[must_use]
    pub fn is_modified(&self) -> bool {
        &self.saved != self.editor.document()
    }
}

#[cfg(test)]
mod tests;
