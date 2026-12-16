//! The generated relief in the document (T-042): its save field and the edits the
//! editor offers. Turning it on or off is one undo step; one slider drag on a setting
//! is one undo step. It changes no layout, so the edits skip the layout and racing
//! line rebuild like the other ground edits.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::state::Editor;
use crate::ground::Relief;

/// Save field holding the generated relief. The web app keeps it as an unknown field.
pub const RELIEF_FIELD: &str = "terrainRelief";
/// Merge key for changes to the settings, so one slider drag is one undo step.
const RELIEF_KEY: &str = "terrain-relief";

/// Takes the relief out of a save's extra fields when it reads and passes
/// [`Relief::check`]; otherwise None, with the field left in the extras so saving
/// writes it back as read.
pub(super) fn take_relief(extras: &mut Map<String, Value>) -> Option<Relief> {
    // Read the field; any problem leaves it as an extra and the track without relief.
    let value = extras.get(RELIEF_FIELD)?;
    let relief = serde_json::from_value::<Relief>(value.clone()).ok()?;
    relief.check().ok()?;
    extras.remove(RELIEF_FIELD);
    Some(relief)
}

impl Document {
    /// The generated relief, or None when the track has none.
    #[must_use]
    pub fn relief(&self) -> Option<Relief> {
        self.relief
    }

    /// Replaces the generated relief; None removes it. A save's unreadable relief field,
    /// kept as an extra, goes too, so it never comes back on the next save.
    ///
    /// # Errors
    /// [`EditError::BadField`] when it fails [`Relief::check`]; nothing changes then.
    pub fn set_relief(&mut self, relief: Option<Relief>) -> Result<(), EditError> {
        if let Some(r) = &relief {
            r.check().map_err(EditError::BadField)?;
        }
        self.meta.scenario_extras.remove(RELIEF_FIELD);
        self.relief = relief;
        Ok(())
    }

    /// Writes the relief into a save when the track has one (so older saves and tracks
    /// without relief stay as they were).
    pub(super) fn write_relief(&self, save: &mut Map<String, Value>) {
        if let Some(relief) = &self.relief {
            save.insert(RELIEF_FIELD.to_owned(), json!(relief));
        }
    }
}

impl Editor {
    /// Turns the generated relief on with `relief`'s settings, changes them, or turns
    /// it off (None). Setting changes within a moment of each other are one undo step;
    /// turning it on or off is always a step of its own.
    ///
    /// # Errors
    /// See [`Document::set_relief`].
    pub fn set_relief(&mut self, relief: Option<Relief>, now_ms: u64) -> Result<(), EditError> {
        // Only a change between two sets of settings merges with the last one.
        let merges = relief.is_some() && self.document().relief().is_some();
        let key = merges.then_some(RELIEF_KEY);
        self.apply_surface(key, now_ms, |d, _| d.set_relief(relief))
    }
}

#[cfg(test)]
mod tests;
