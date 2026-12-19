//! Giving a kerb a saved preset's width, height and look in one edit (user presets).

use super::document::{Document, EditError};
use super::state::Editor;
use crate::presets::KerbPreset;

impl Document {
    /// Gives kerb `id` the preset's profile, width, height, points, ribs and colours. Its
    /// side and ends stay as they are.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a preset the kerb list refuses.
    pub fn apply_kerb_preset(&mut self, id: &str, preset: &KerbPreset) -> Result<(), EditError> {
        self.edit_kerb(id, |k| {
            k.profile = preset.profile;
            k.width_m = preset.width_m;
            k.height_m = preset.height_m;
            k.look = preset.look.clone();
        })
    }
}

impl Editor {
    /// Gives kerb `id` the preset's look, as one undo step.
    ///
    /// # Errors
    /// See [`Document::apply_kerb_preset`].
    pub fn apply_kerb_preset(
        &mut self,
        id: &str,
        preset: &KerbPreset,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.apply_kerb_preset(id, preset))
    }
}

#[cfg(test)]
mod tests;
