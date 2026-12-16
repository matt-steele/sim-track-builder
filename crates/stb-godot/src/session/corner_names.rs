//! Corner names in the session (T-041): reading and setting the name of an element,
//! which the export writes to `data/sections.ini`.

use stb_core::editor::MAX_CORNER_NAME_CHARS;

use super::{Session, describe_error};

impl Session {
    /// The name of element `index`, or an empty string when it has none.
    #[must_use]
    pub fn corner_name(&self, index: usize) -> String {
        let doc = self.editor().document();
        doc.corner_name(index).unwrap_or_default().to_owned()
    }

    /// Names element `index`; an empty name clears it. One undo step per name typed.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn set_corner_name(&mut self, index: usize, name: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_corner_name(index, name, now)
            .map_err(describe_error)
    }

    /// The most characters a name keeps.
    #[must_use]
    pub fn max_corner_name_chars() -> usize {
        MAX_CORNER_NAME_CHARS
    }
}

#[cfg(test)]
mod tests;
