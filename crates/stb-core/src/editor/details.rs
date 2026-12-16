//! The track's picker details in the document (B-09): the save field they live in, the
//! one edit the editor offers (set a detail by its name), and the undo step it makes.
//!
//! Details never move the layout, so like the grid they skip the layout rebuild. They
//! are saved only when something is set, so files from before this existed read and
//! write as before.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::state::Editor;
use crate::details::{EXPORT_FOLDER_KEY, EXPORT_ID_KEY, TrackDetails};

/// Save field holding the details. The web app keeps it as an unknown field.
pub const DETAILS_FIELD: &str = "trackDetails";
/// Merge key prefix for changes to one detail, so typing in a field is one undo step.
const DETAIL_KEY: &str = "track-detail";

/// Takes the details out of a save's extra fields when they read. Otherwise the field
/// stays in the extras (so saving writes it back as read) and the track has none.
pub(super) fn take_details(extras: &mut Map<String, Value>) -> TrackDetails {
    let read = extras
        .get(DETAILS_FIELD)
        .and_then(|v| serde_json::from_value::<TrackDetails>(v.clone()).ok());
    match read {
        Some(details) => {
            extras.remove(DETAILS_FIELD);
            details
        }
        None => TrackDetails::default(),
    }
}

impl Document {
    /// The track's picker details.
    #[must_use]
    pub fn details(&self) -> &TrackDetails {
        &self.details
    }

    /// Sets the detail called `name` (see [`crate::details::DETAIL_FIELDS`]) to `text`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown name or a text that is too long or bad;
    /// nothing changes then.
    pub fn set_detail(&mut self, name: &str, text: &str) -> Result<(), EditError> {
        let mut next = self.details.clone();
        next.set(name, text)
            .map_err(|e| EditError::BadField(e.to_string()))?;
        self.details = next;
        Ok(())
    }

    /// Writes the details into a save, when any is set.
    pub(super) fn write_details(&self, save: &mut Map<String, Value>) {
        if !self.details.is_empty() {
            save.insert(DETAILS_FIELD.to_owned(), json!(self.details));
        }
    }
}

impl Document {
    /// Sets where the track last exported to (T-152): its track id and folder.
    ///
    /// # Errors
    /// [`EditError::BadField`] when either text is too long; nothing changes then.
    pub fn set_export_target(&mut self, id: &str, folder: &str) -> Result<(), EditError> {
        let mut next = self.details.clone();
        for (key, text) in [(EXPORT_ID_KEY, id), (EXPORT_FOLDER_KEY, folder)] {
            next.set(key, text)
                .map_err(|e| EditError::BadField(e.to_string()))?;
        }
        self.details = next;
        Ok(())
    }

    /// Copies `from`'s export target onto this document, for undo and redo to keep.
    pub(super) fn keep_export_target(&mut self, from: &Document) {
        self.details.export_id.clone_from(&from.details.export_id);
        self.details
            .export_folder
            .clone_from(&from.details.export_folder);
    }
}

impl Editor {
    /// Remembers where the track exported to. It is not an edit: it makes no undo
    /// step, and undo and redo keep it as it is.
    ///
    /// # Errors
    /// See [`Document::set_export_target`].
    pub fn set_export_target(&mut self, id: &str, folder: &str) -> Result<(), EditError> {
        self.doc.set_export_target(id, folder)
    }

    /// Sets one detail. Rapid changes to the same detail make one undo step.
    ///
    /// # Errors
    /// See [`Document::set_detail`].
    pub fn set_detail(&mut self, name: &str, text: &str, now_ms: u64) -> Result<(), EditError> {
        let key = format!("{DETAIL_KEY}:{name}");
        self.apply_surface(Some(&key), now_ms, |d, _| d.set_detail(name, text))
    }
}

#[cfg(test)]
mod tests;
