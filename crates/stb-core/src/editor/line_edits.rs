//! The user's changes to the racing line (LINE-3, LINE-5): moved or removed default
//! points and points added on the track. A port of the web app's `state/line-edits.ts`.
//!
//! The document keeps the edits; the editor rebuilds the racing line from them after
//! every change, so the line, the preview and the export always agree. Saves keep the
//! web app's `lineEdits` and `addedPoints` fields, so files move freely between the two.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use crate::line::{AddedPoint, HandleEdit, HandleEdits, HandleKind};

/// Save field holding the moves of the line's own points.
const LINE_EDITS_FIELD: &str = "lineEdits";
/// Save field holding the points the user added.
const ADDED_POINTS_FIELD: &str = "addedPoints";
/// Prefix of added point ids, as the web app writes them (`u1`, `u2`, ...).
const ADDED_ID_PREFIX: &str = "u";

/// The racing line edits a document carries.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LineEdits {
    /// Moves and removals of the line's own entry, apex and exit points, by handle id.
    pub edits: HandleEdits,
    /// Points the user added, in the order they were added.
    pub added: Vec<AddedPoint>,
}

impl LineEdits {
    /// True when the line differs from the default: something moved, removed or added.
    #[must_use]
    pub fn is_edited(&self) -> bool {
        !self.edits.is_empty() || !self.added.is_empty()
    }

    /// Takes the line fields out of a save's extra fields. A field that does not read
    /// as line edits is left in the extras untouched, so saving writes it back as it was.
    pub(super) fn take_from(extras: &mut Map<String, Value>) -> Self {
        Self {
            edits: take_field(extras, LINE_EDITS_FIELD).unwrap_or_default(),
            added: take_field(extras, ADDED_POINTS_FIELD).unwrap_or_default(),
        }
    }

    /// Writes the line fields into a save; an empty field is left out, as the web app does.
    pub(super) fn write_into(&self, save: &mut Map<String, Value>) {
        if !self.edits.is_empty() {
            save.insert(LINE_EDITS_FIELD.to_owned(), json!(self.edits));
        }
        if !self.added.is_empty() {
            save.insert(ADDED_POINTS_FIELD.to_owned(), json!(self.added));
        }
    }

    /// The id for the next added point: one more than the largest `u<number>` in use,
    /// so a deleted point's id is never handed out again in the same list.
    fn next_point_id(&self) -> String {
        let used = self
            .added
            .iter()
            .filter_map(|p| p.id.strip_prefix(ADDED_ID_PREFIX)?.parse::<u64>().ok());
        format!("{ADDED_ID_PREFIX}{}", used.max().unwrap_or(0) + 1)
    }
}

/// Removes `key` from `extras` and reads it as `T`; puts it back and returns `None` if it does not read.
fn take_field<T: serde::de::DeserializeOwned>(
    extras: &mut Map<String, Value>,
    key: &str,
) -> Option<T> {
    let value = extras.remove(key)?;
    let read = serde_json::from_value(value.clone()).ok();
    if read.is_none() {
        extras.insert(key.to_owned(), value);
    }
    read
}

/// Checks that every number of an edit is finite, so the line can never be built from NaN.
fn finite(values: &[f64]) -> Result<(), EditError> {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(EditError::BadField(
            "a racing line point needs real numbers".to_owned(),
        ))
    }
}

impl Document {
    /// The racing line edits.
    #[must_use]
    pub fn line_edits(&self) -> &LineEdits {
        &self.line
    }

    /// Moves one of the line's own points: `along_m` from its default place along the track and
    /// `offset_m` across it (positive left). The line generator clamps both to the track.
    ///
    /// # Errors
    /// [`EditError::BadField`] for a value that is not a finite number.
    pub fn move_handle(&mut self, id: &str, along_m: f64, offset_m: f64) -> Result<(), EditError> {
        finite(&[along_m, offset_m])?;
        self.line.edits.insert(
            id.to_owned(),
            HandleEdit {
                along_m,
                offset_m,
                removed: false,
            },
        );
        Ok(())
    }

    /// Removes one of the line's own points; reset and undo bring it back.
    pub fn remove_handle(&mut self, id: &str) {
        let removed = HandleEdit {
            removed: true,
            ..HandleEdit::default()
        };
        self.line.edits.insert(id.to_owned(), removed);
    }

    /// Adds a point at centreline distance `track_s` and offset `offset_m`, as `kind` when given.
    /// Returns its new id.
    ///
    /// # Errors
    /// [`EditError::BadField`] for a value that is not a finite number.
    pub fn add_point(
        &mut self,
        track_s: f64,
        offset_m: f64,
        kind: Option<HandleKind>,
    ) -> Result<String, EditError> {
        finite(&[track_s, offset_m])?;
        let id = self.line.next_point_id();
        self.line.added.push(AddedPoint {
            id: id.clone(),
            track_s,
            offset_m,
            kind,
        });
        Ok(id)
    }

    /// Moves an added point to centreline distance `track_s` and offset `offset_m`, keeping its kind.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a value that is not a finite number.
    pub fn move_point(&mut self, id: &str, track_s: f64, offset_m: f64) -> Result<(), EditError> {
        finite(&[track_s, offset_m])?;
        let point = self.line.added.iter_mut().find(|p| p.id == id);
        let point = point
            .ok_or_else(|| EditError::BadField(format!("there is no racing line point {id}")))?;
        (point.track_s, point.offset_m) = (track_s, offset_m);
        Ok(())
    }

    /// Removes an added point; nothing happens for an unknown id.
    pub fn remove_point(&mut self, id: &str) {
        self.line.added.retain(|p| p.id != id);
    }

    /// Puts the line back to the default line: no moved, removed or added points (LINE-5).
    pub fn reset_line(&mut self) {
        self.line = LineEdits::default();
    }
}

#[cfg(test)]
mod tests;
