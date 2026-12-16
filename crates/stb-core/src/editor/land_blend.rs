//! The land's falloff settings in the document (T-164): their save field and the edit
//! the editor offers. One slider drag is one undo step. They change no layout, so the
//! edit skips the layout and racing line rebuild like the other ground edits.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::state::Editor;
use crate::ground::LandBlend;

/// Save field holding the land's falloff settings. The web app keeps it as an unknown field.
pub const LAND_BLEND_FIELD: &str = "landBlend";
/// Merge key for changes to the settings, so one slider drag is one undo step.
const BLEND_KEY: &str = "land-blend";

/// Takes the falloff settings out of a save's extra fields when they read and pass
/// [`LandBlend::check`]; otherwise the defaults, with the field left in the extras so
/// saving writes it back as read.
pub(super) fn take_land_blend(extras: &mut Map<String, Value>) -> LandBlend {
    // Read the field; any problem leaves it as an extra and keeps the defaults.
    let Some(value) = extras.get(LAND_BLEND_FIELD) else {
        return LandBlend::default();
    };
    let Ok(blend) = serde_json::from_value::<LandBlend>(value.clone()) else {
        return LandBlend::default();
    };
    if blend.check().is_err() {
        return LandBlend::default();
    }
    extras.remove(LAND_BLEND_FIELD);
    blend
}

impl Document {
    /// The land's falloff settings.
    #[must_use]
    pub fn land_blend(&self) -> LandBlend {
        self.land_blend
    }

    /// Replaces the land's falloff settings.
    ///
    /// # Errors
    /// [`EditError::BadField`] when they fail [`LandBlend::check`]; nothing changes then.
    pub fn set_land_blend(&mut self, blend: LandBlend) -> Result<(), EditError> {
        blend.check().map_err(EditError::BadField)?;
        self.land_blend = blend;
        Ok(())
    }

    /// Writes the falloff settings into a save, unless they are the defaults (so older
    /// saves and untouched tracks stay as they were).
    pub(super) fn write_land_blend(&self, save: &mut Map<String, Value>) {
        if self.land_blend != LandBlend::default() {
            save.insert(LAND_BLEND_FIELD.to_owned(), json!(self.land_blend));
        }
    }
}

impl Editor {
    /// Sets the land's falloff settings. One slider drag is one undo step.
    ///
    /// # Errors
    /// See [`Document::set_land_blend`].
    pub fn set_land_blend(&mut self, blend: LandBlend, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(Some(BLEND_KEY), now_ms, |d, _| d.set_land_blend(blend))
    }
}

#[cfg(test)]
mod tests;
