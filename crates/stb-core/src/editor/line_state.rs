//! The editor's racing line actions (LINE-3, LINE-5): drag a point, add one, remove one,
//! reset. Each is one undo step (a drag merges into one), and the line is rebuilt after it.
//! The layout does not change, so these edits are placed as they are, with no hold-still fit.

use super::document::{Document, EditError};
use super::state::{Editor, Placement};
use crate::layout::Layout;
use crate::line::{
    DEFAULT_EDGE_MARGIN_M, HandleKind, LineGenerator, LineHandle, LineInput, RacingLine,
    WidestArcLine,
};

/// Merge key prefix for dragging one racing line point.
const LINE_POINT_KEY: &str = "line-point:";

/// The racing line `doc`'s line edits give on `layout`.
pub(super) fn racing_line(doc: &Document, layout: &Layout) -> RacingLine {
    let edits = doc.line_edits();
    WidestArcLine.compute(&LineInput {
        layout,
        edge_margin_m: DEFAULT_EDGE_MARGIN_M,
        edits: &edits.edits,
        added: &edits.added,
    })
}

impl Editor {
    /// The racing line on the current layout, with the document's edits.
    #[must_use]
    pub fn racing_line(&self) -> &RacingLine {
        &self.line
    }

    /// The racing line point with id `id`.
    fn handle(&self, id: &str) -> Result<&LineHandle, EditError> {
        self.line
            .handles
            .iter()
            .find(|h| h.id == id)
            .ok_or_else(|| EditError::BadField(format!("there is no racing line point {id}")))
    }

    /// Drags point `id` to centreline distance `track_s` and offset `offset_m` (positive left).
    /// One of the line's own points keeps its move from its default place; an added point keeps
    /// its new place. The line generator clamps it to its room. One drag is one undo step.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a value that is not a finite number.
    pub fn move_line_point(
        &mut self,
        id: &str,
        track_s: f64,
        offset_m: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let handle = self.handle(id)?;
        let (added, along) = (handle.added, track_s - handle.default_track_s);
        let key = format!("{LINE_POINT_KEY}{id}");
        self.apply_placed(Placement::AsEdited, Some(&key), now_ms, |d| {
            if added {
                d.move_point(id, track_s, offset_m)?;
            } else {
                d.move_handle(id, along, offset_m)?;
            }
            Ok(None)
        })
    }

    /// Adds a point to the line at `track_s` and `offset_m`, as `kind` when given (LINE-3).
    /// Returns its id, so the view can select it.
    ///
    /// # Errors
    /// [`EditError::BadField`] for a value that is not a finite number.
    pub fn add_line_point(
        &mut self,
        track_s: f64,
        offset_m: f64,
        kind: Option<HandleKind>,
        now_ms: u64,
    ) -> Result<String, EditError> {
        let mut id = String::new();
        self.apply_placed(Placement::AsEdited, None, now_ms, |d| {
            id = d.add_point(track_s, offset_m, kind)?;
            Ok(None)
        })?;
        Ok(id)
    }

    /// Removes point `id`: an added point goes; one of the line's own points is hidden until
    /// reset or undo.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn remove_line_point(&mut self, id: &str, now_ms: u64) -> Result<(), EditError> {
        let added = self.handle(id)?.added;
        self.apply_placed(Placement::AsEdited, None, now_ms, |d| {
            if added {
                d.remove_point(id);
            } else {
                d.remove_handle(id);
            }
            Ok(None)
        })
    }

    /// Puts the line back to the default line (LINE-5). Nothing to reset makes no undo step.
    ///
    /// # Errors
    /// Never in practice; kept for a uniform API.
    pub fn reset_line(&mut self, now_ms: u64) -> Result<(), EditError> {
        self.apply_placed(Placement::AsEdited, None, now_ms, |d| {
            d.reset_line();
            Ok(None)
        })
    }
}

#[cfg(test)]
mod tests;
