//! Editing single grid slots and pit boxes (T-090, SURF-4): moving one to a place on
//! the lap, adding one there, removing one and putting one back. Places are given as a
//! lap distance and a sideways offset (metres left of the centreline), which is what
//! the map reports; the design stores them as nudges from where its rules put the
//! marker (see [`crate::grid::Nudge`]).

use super::document::{Document, EditError};
use super::state::Editor;
use crate::grid::{GridShape, MAX_NUDGE_ALONG_M, MAX_NUDGE_LATERAL_M, MarkerKind, Nudge};
use crate::layout::Layout;

/// Merge key prefix for drags of one marker, so a drag is one undo step.
const MOVE_KEY: &str = "grid-move";

/// `delta` as the short way round a closed lap, or as it is on an open one.
fn wrapped(delta: f64, layout: &Layout) -> f64 {
    if layout.closed {
        let half = layout.length_m / 2.0;
        (delta + half).rem_euclid(layout.length_m) - half
    } else {
        delta
    }
}

/// The nudge that puts marker `index` of `kind` at lap distance `s` and `lateral` metres
/// left of the centreline, when the start line is at `line_s`. It is held to the nudge
/// limits, so a drag far from the line stops at the furthest allowed place.
fn nudge_for(
    shape: &GridShape,
    layout: &Layout,
    kind: MarkerKind,
    index: usize,
    line_s: f64,
    place: (f64, f64),
) -> Nudge {
    let (s, lateral) = place;
    // The shape's own rules, with no move on this marker.
    let mut plain = *shape;
    plain.slot_nudges[index] = Nudge::NONE;
    plain.box_nudges[index] = Nudge::NONE;
    let (along, designed_lateral) = match kind {
        MarkerKind::Slot => {
            let (behind, designed) = plain.slot_offset(index);
            (behind - wrapped(line_s - s, layout), designed)
        }
        MarkerKind::Box => {
            let half = layout.track_at(s.clamp(0.0, layout.length_m)).half_width;
            (
                wrapped(s - line_s, layout) - plain.pit_ahead(index),
                plain.pit_lateral(index, half, half),
            )
        }
    };
    Nudge {
        along_m: along.clamp(-MAX_NUDGE_ALONG_M, MAX_NUDGE_ALONG_M),
        lateral_m: (lateral - designed_lateral).clamp(-MAX_NUDGE_LATERAL_M, MAX_NUDGE_LATERAL_M),
    }
}

impl Document {
    /// Whether a marker of `kind` numbered `index` is in the design.
    fn has_marker(&self, kind: MarkerKind, index: usize) -> bool {
        index
            < match kind {
                MarkerKind::Slot => self.grid.slots,
                MarkerKind::Box => self.grid.boxes,
            }
    }
}

impl Editor {
    /// The start line's lap distance, or the reason there is none to measure from.
    fn grid_line_s(&self, kind: MarkerKind) -> Result<f64, EditError> {
        if kind == MarkerKind::Box && self.document().pit_lane().is_some() {
            return Err(EditError::BadField(
                "a pit lane holds the pit boxes; edit them there".to_owned(),
            ));
        }
        self.start_marks()
            .map(|marks| marks.line_s)
            .ok_or_else(|| EditError::BadField("there is no start line to place from".to_owned()))
    }

    /// Moves slot or box `index` to lap distance `s`, `lateral` metres left of the
    /// centreline. Moves of one marker in quick succession make one undo step.
    ///
    /// # Errors
    /// [`EditError::BadField`] when there is no such marker or no start line, or a pit lane
    /// holds the boxes.
    pub fn move_marker(
        &mut self,
        kind: MarkerKind,
        index: usize,
        place: (f64, f64),
        now_ms: u64,
    ) -> Result<(), EditError> {
        let line_s = self.grid_line_s(kind)?;
        let key = format!("{MOVE_KEY}:{kind:?}:{index}");
        self.apply_surface(Some(&key), now_ms, |doc, layout| {
            if !doc.has_marker(kind, index) {
                return Err(EditError::BadField(format!("no {kind:?} {index}")));
            }
            let nudge = nudge_for(&doc.grid.shape, layout, kind, index, line_s, place);
            doc.grid
                .nudge(kind, index, nudge)
                .map_err(|e| EditError::BadField(e.to_string()))
        })
    }

    /// Adds a slot or box at the end of the list, at lap distance `s`, `lateral` metres
    /// left of the centreline.
    ///
    /// # Errors
    /// [`EditError::BadField`] at the most slots or boxes, with no start line, or when a
    /// pit lane holds the boxes.
    pub fn add_marker_at(
        &mut self,
        kind: MarkerKind,
        place: (f64, f64),
        now_ms: u64,
    ) -> Result<(), EditError> {
        let line_s = self.grid_line_s(kind)?;
        self.apply_surface(None, now_ms, |doc, layout| {
            // Add it where the rules put it, then move it to the place asked for.
            doc.grid
                .add_marker(kind, Nudge::NONE)
                .map_err(|e| EditError::BadField(e.to_string()))?;
            let index = match kind {
                MarkerKind::Slot => doc.grid.slots,
                MarkerKind::Box => doc.grid.boxes,
            } - 1;
            let nudge = nudge_for(&doc.grid.shape, layout, kind, index, line_s, place);
            doc.grid
                .nudge(kind, index, nudge)
                .map_err(|e| EditError::BadField(e.to_string()))
        })
    }

    /// Removes slot or box `index`; the ones after it move up a number.
    ///
    /// # Errors
    /// [`EditError::BadField`] when there is no such marker or it is the last of its kind.
    pub fn remove_marker(
        &mut self,
        kind: MarkerKind,
        index: usize,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |doc, _| {
            doc.grid
                .remove_marker(kind, index)
                .map_err(|e| EditError::BadField(e.to_string()))
        })
    }

    /// Puts slot or box `index` back where the design's rules place it.
    ///
    /// # Errors
    /// [`EditError::BadField`] when there is no such marker.
    pub fn reset_marker(
        &mut self,
        kind: MarkerKind,
        index: usize,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |doc, _| {
            doc.grid
                .nudge(kind, index, Nudge::NONE)
                .map_err(|e| EditError::BadField(e.to_string()))
        })
    }
}

#[cfg(test)]
mod tests;
