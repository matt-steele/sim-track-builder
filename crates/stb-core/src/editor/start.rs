//! Choosing the start/finish straight (T-073). By default export puts the start
//! line, grid and pit boxes on the straightest stretch of the lap. The user can
//! instead pin them to one straight; export then fits them inside that element.
//!
//! The choice is kept by element id, so it follows the straight through edits. It
//! only counts while that id exists and is still a straight: deleting the element or
//! turning it into a corner falls back to automatic placement, and undo brings it back.
//!
//! On a chosen straight the start line is a draggable part of it: its distance from
//! the straight's start is kept, the grid fits behind it and the pits ahead.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::state::{Editor, Placement};
use crate::export::{ExportError, StartAt};
use crate::layout::ElementSpec;
use crate::scene::{
    DEFAULT_GRID_SLOTS, DEFAULT_PIT_BOXES, MarkerLayout, SceneError, StraightFit, fit_on_straight,
};

/// Save field holding the start/finish element's id. The web app ignores it.
pub const START_FIELD: &str = "startElement";
/// Save field holding the start line's distance along that straight, metres.
pub const START_LINE_FIELD: &str = "startLineM";
/// Merge key for dragging the start line, so one drag is one undo step.
const START_LINE_KEY: &str = "start-line";
/// The grid and pits asked for when none are set: the export defaults.
pub const WANTED_MARKERS: MarkerLayout = MarkerLayout {
    grid_slots: DEFAULT_GRID_SLOTS,
    pit_boxes: DEFAULT_PIT_BOXES,
};

/// Takes the start/finish id out of a save's extra fields, if it is there and a string.
pub(super) fn take_start(extras: &mut Map<String, Value>) -> Option<String> {
    match extras.remove(START_FIELD)? {
        Value::String(id) if !id.is_empty() => Some(id),
        _ => None,
    }
}

/// Takes the start line distance out of a save's extra fields, if it is a finite number.
pub(super) fn take_start_line(extras: &mut Map<String, Value>) -> Option<f64> {
    extras
        .remove(START_LINE_FIELD)?
        .as_f64()
        .filter(|m| m.is_finite())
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
        // A different straight starts with its line at the best place.
        if self.start.as_ref() != Some(&self.ids[index]) {
            self.start_line_m = None;
        }
        self.start = Some(self.ids[index].clone());
        Ok(())
    }

    /// Where the user put the start line on the chosen straight, metres from its
    /// start, or `None` when it goes where the most grid slots fit.
    #[must_use]
    pub fn start_line_m(&self) -> Option<f64> {
        self.start_element().and(self.start_line_m)
    }

    /// Writes the start/finish id into a save, when one is chosen and still counts.
    pub(super) fn write_start(&self, save: &mut Map<String, Value>) {
        if let Some(index) = self.start_element() {
            save.insert(START_FIELD.to_owned(), json!(self.ids[index]));
            if let Some(line_m) = self.start_line_m {
                save.insert(START_LINE_FIELD.to_owned(), json!(line_m));
            }
        }
    }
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

    /// The start line and the markers that fit around it on the chosen straight, or
    /// `None` for automatic placement.
    ///
    /// # Errors
    /// [`SceneError::StartTooShort`] when the straight cannot hold one slot and one box.
    #[must_use]
    pub fn start_fit(&self) -> Option<Result<StraightFit, SceneError>> {
        let index = self.document().start_element()?;
        let length = self.layout().element_length_m(index);
        Some(fit_on_straight(
            length,
            self.document().start_line_m(),
            WANTED_MARKERS,
        ))
    }

    /// Lap distance of the start line on the chosen straight, metres, or `None` for
    /// automatic placement or a straight too short for it.
    #[must_use]
    pub fn start_line_distance(&self) -> Option<f64> {
        let fit = self.start_fit()?.ok()?;
        let index = self.document().start_element()?;
        Some(self.layout().element_starts[index] + fit.line_m)
    }

    /// The start line export should use: the chosen one, or `None` for automatic placement.
    ///
    /// # Errors
    /// [`ExportError::Scene`] when the chosen straight is too short.
    pub fn export_start(&self) -> Result<Option<StartAt>, ExportError> {
        let Some(fit) = self.start_fit().transpose()? else {
            return Ok(None);
        };
        let index = self.document().start_element().unwrap_or_default();
        Ok(Some(StartAt {
            distance_m: self.layout().element_starts[index] + fit.line_m,
            markers: fit.markers,
        }))
    }

    /// Drags the start line to `line_m` metres along the chosen straight (clamped to it).
    /// One drag is one undo step; the layout does not move.
    ///
    /// # Errors
    /// [`EditError::BadField`] with no straight chosen or a value that is not finite.
    pub fn set_start_line(&mut self, line_m: f64, now_ms: u64) -> Result<(), EditError> {
        let index = self.document().start_element().ok_or_else(|| {
            EditError::BadField("choose a start/finish straight first".to_owned())
        })?;
        if !line_m.is_finite() {
            return Err(EditError::BadField(
                "the start line position must be a number".to_owned(),
            ));
        }
        let at = line_m.clamp(0.0, self.layout().element_length_m(index));
        self.apply_placed(Placement::AsEdited, Some(START_LINE_KEY), now_ms, |d| {
            d.start_line_m = Some(at);
            Ok(None)
        })
    }
}

#[cfg(test)]
mod tests;
