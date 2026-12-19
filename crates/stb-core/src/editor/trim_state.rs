//! The editor's edge trim edits: each one an undo step, a drag of one point merged into a
//! single step. Trims never change the centreline, so like walls they skip the layout and
//! racing line rebuild; the layout's samples take the new trims at once.

use super::document::EditError;
use super::state::Editor;
use crate::pit::Side;
use crate::trim::{EdgeTrim, apply_edge_trims};

/// Merge key prefix for drags of one trim point.
const TRIM_KEY: &str = "edge-trim";

impl Editor {
    /// Puts the document's edge trims onto the layout's samples.
    pub(super) fn refresh_edge_trims(&mut self) {
        apply_edge_trims(&mut self.layout, self.doc.ids(), self.doc.edge_trims());
    }

    /// The edge trim points, in the order added.
    #[must_use]
    pub fn edge_trims(&self) -> &[EdgeTrim] {
        self.document().edge_trims()
    }

    /// Adds a trim of `trim_m` on `side` at centreline distance `s`; returns its index.
    ///
    /// # Errors
    /// See [`super::Document::add_edge_trim`].
    pub fn add_edge_trim(
        &mut self,
        side: Side,
        (s, trim_m): (f64, f64),
        now_ms: u64,
    ) -> Result<usize, EditError> {
        let at = self.station_at_s(s)?;
        self.apply_surface(None, now_ms, |d, layout| {
            d.add_edge_trim((side, at), trim_m, layout)
        })
    }

    /// Puts trim point `index` at centreline distance `s` with trim `trim_m`. One drag
    /// is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::place_edge_trim`].
    pub fn place_edge_trim(
        &mut self,
        index: usize,
        (s, trim_m): (f64, f64),
        now_ms: u64,
    ) -> Result<(), EditError> {
        let at = self.station_at_s(s)?;
        let key = format!("{TRIM_KEY}:{index}");
        self.apply_surface(Some(&key), now_ms, |d, layout| {
            d.place_edge_trim(index, (at, trim_m), layout)
        })
    }

    /// Removes trim point `index`.
    ///
    /// # Errors
    /// See [`super::Document::remove_edge_trim`].
    pub fn remove_edge_trim(&mut self, index: usize, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.remove_edge_trim(index))
    }
}

#[cfg(test)]
mod tests;
