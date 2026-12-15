//! Choosing the start/finish straight (T-073). By default export puts the start
//! line, grid and pit boxes on the straightest stretch of the lap. The user can
//! instead pin them to one straight; export then fits them inside that element.
//!
//! The choice is kept by element id, so it follows the straight through edits. It
//! only counts while that id exists and is still a straight: deleting the element or
//! turning it into a corner falls back to automatic placement, and undo brings it back.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::state::{Editor, Placement};
use crate::layout::{ElementSpec, Layout};

/// Save field holding the start/finish element's id. The web app ignores it.
pub const START_FIELD: &str = "startElement";

/// Takes the start/finish id out of a save's extra fields, if it is there and a string.
pub(super) fn take_start(extras: &mut Map<String, Value>) -> Option<String> {
    match extras.remove(START_FIELD)? {
        Value::String(id) if !id.is_empty() => Some(id),
        _ => None,
    }
}

impl Document {
    /// Index of the chosen start/finish straight, or `None` for automatic placement.
    #[must_use]
    pub fn start_element(&self) -> Option<usize> {
        let id = self.start.as_ref()?;
        let index = self.ids.iter().position(|i| i == id)?;
        matches!(self.track.elements[index], ElementSpec::Straight(_)).then_some(index)
    }

    /// Chooses the straight at `index` as the start/finish, or automatic placement with `None`.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`] past the end; [`EditError::BadField`] for an element
    /// that is not a straight.
    pub fn set_start_element(&mut self, index: Option<usize>) -> Result<(), EditError> {
        let Some(index) = index else {
            self.start = None;
            return Ok(());
        };
        if !matches!(self.element(index)?, ElementSpec::Straight(_)) {
            return Err(EditError::BadField(
                "only a straight can be the start/finish".to_owned(),
            ));
        }
        self.start = Some(self.ids[index].clone());
        Ok(())
    }

    /// Writes the start/finish id into a save, when one is chosen and still counts.
    pub(super) fn write_start(&self, save: &mut Map<String, Value>) {
        if let Some(index) = self.start_element() {
            save.insert(START_FIELD.to_owned(), json!(self.ids[index]));
        }
    }
}

/// The lap distances `(from, to)` in metres that the chosen start/finish straight
/// covers in `layout`, or `None` for automatic placement.
#[must_use]
pub fn start_span(doc: &Document, layout: &Layout) -> Option<(f64, f64)> {
    let index = doc.start_element()?;
    let from = *layout.element_starts.get(index)?;
    Some((from, from + layout.element_length_m(index)))
}

impl Editor {
    /// Chooses the straight at `index` as the start/finish, or automatic placement with
    /// `None`. One undo step; the layout does not move.
    ///
    /// # Errors
    /// See [`Document::set_start_element`].
    pub fn set_start_element(
        &mut self,
        index: Option<usize>,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_placed(Placement::AsEdited, None, now_ms, |d| {
            d.set_start_element(index).map(|()| None)
        })
    }
}

#[cfg(test)]
mod tests;
