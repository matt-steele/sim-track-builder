//! The sky and light settings in the document (T-SKY): their save field and the edit the
//! editor offers. One slider drag is one undo step. They change no layout, so the edit
//! skips the layout and racing line rebuild like the ground edits.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::state::Editor;
use crate::export::ExportSpec;
use crate::sky::SkySettings;

/// Save field holding the sky settings. The web app keeps it as an unknown field.
pub const SKY_FIELD: &str = "sky";
/// Merge key for changes to the settings, so one slider drag is one undo step.
const SKY_KEY: &str = "sky";

/// Takes the sky settings out of a save's extra fields when they read and pass
/// [`SkySettings::check`]; otherwise the defaults, with the field left in the extras
/// so saving writes it back as read.
pub(super) fn take_sky(extras: &mut Map<String, Value>) -> SkySettings {
    // Read the field; any problem leaves it as an extra and keeps the defaults.
    let Some(value) = extras.get(SKY_FIELD) else {
        return SkySettings::default();
    };
    let Ok(sky) = serde_json::from_value::<SkySettings>(value.clone()) else {
        return SkySettings::default();
    };
    if sky.check().is_err() {
        return SkySettings::default();
    }
    extras.remove(SKY_FIELD);
    sky
}

impl Document {
    /// The sky and light settings.
    #[must_use]
    pub fn sky(&self) -> SkySettings {
        self.sky
    }

    /// Replaces the sky and light settings.
    ///
    /// # Errors
    /// [`EditError::BadField`] when they fail [`SkySettings::check`]; nothing changes then.
    pub fn set_sky(&mut self, sky: SkySettings) -> Result<(), EditError> {
        sky.check().map_err(EditError::BadField)?;
        self.sky = sky;
        Ok(())
    }

    /// Writes the sky settings into a save, unless they are the defaults (so older
    /// saves and untouched tracks stay as they were).
    pub(super) fn write_sky(&self, save: &mut Map<String, Value>) {
        if self.sky != SkySettings::default() {
            save.insert(SKY_FIELD.to_owned(), json!(self.sky));
        }
    }

    /// `spec` with the track's sky settings, for `lighting.ini` and the geotags.
    #[must_use]
    pub fn with_sky(&self, spec: ExportSpec) -> ExportSpec {
        ExportSpec {
            sky: self.sky,
            ..spec
        }
    }
}

impl Editor {
    /// Sets the sky and light settings. One slider drag is one undo step.
    ///
    /// # Errors
    /// See [`Document::set_sky`].
    pub fn set_sky(&mut self, sky: SkySettings, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(Some(SKY_KEY), now_ms, |d, _| d.set_sky(sky))
    }
}

#[cfg(test)]
mod tests;
