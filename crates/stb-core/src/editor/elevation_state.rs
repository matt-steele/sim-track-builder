//! The editor's elevation point edits (T-018): each one an undo step, with drags
//! of one point merged into a single step. Elevation edits never change the
//! layout, so they skip the layout and racing line rebuild that other edits need,
//! which keeps live dragging cheap.

use super::document::{Document, EditError};
use super::elevation_edit::Edge;
use super::state::Editor;
use crate::layout::{Layout, Station};
use crate::surface::{CurveError, ElevationBaseline};

/// Merge key prefix for slides of one point.
const MOVE_KEY: &str = "elevation-move";
/// Merge key prefix for height changes of one point.
const HEIGHT_KEY: &str = "elevation-height";

impl Editor {
    /// Runs `edit` on a copy of the document with the current layout; keeps it, with
    /// an undo step, when it succeeds and changes something.
    pub(super) fn apply_surface<T>(
        &mut self,
        key: Option<&str>,
        now_ms: u64,
        edit: impl FnOnce(&mut Document, &Layout) -> Result<T, EditError>,
    ) -> Result<T, EditError> {
        // The layout is untouched, so only the document and history change.
        let follow = self.sectors_to_follow();
        let mut next = self.doc.clone();
        let out = edit(&mut next, self.layout())?;
        if next != self.doc {
            let before = std::mem::replace(&mut self.doc, next);
            self.history.record(before, key, now_ms);
            self.refresh_edge_trims();
            // Automatic sector lines move with the timing line, in the same step (T-157).
            self.follow_timing_line(follow);
        }
        Ok(out)
    }

    /// The elevation baseline on the current layout.
    ///
    /// # Errors
    /// [`CurveError`] only for a layout too degenerate to hold distinct points.
    pub fn elevation_baseline(&self) -> Result<ElevationBaseline, CurveError> {
        self.document().elevation_baseline(self.layout())
    }

    /// Adds a linked elevation point at `at`, `height_m` high; returns its id.
    ///
    /// # Errors
    /// See [`Document::add_elevation_point`].
    pub fn add_elevation_point(
        &mut self,
        at: Station,
        height_m: f64,
        now_ms: u64,
    ) -> Result<String, EditError> {
        self.apply_surface(None, now_ms, |d, layout| {
            d.add_elevation_point(at, height_m, layout)
        })
    }

    /// Slides elevation point `id` to `at`. One drag is one undo step.
    ///
    /// # Errors
    /// See [`Document::move_elevation_point`].
    pub fn move_elevation_point(
        &mut self,
        id: &str,
        at: Station,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{MOVE_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, layout| {
            d.move_elevation_point(id, at, layout)
        })
    }

    /// Sets a height of elevation point `id`. One drag is one undo step.
    ///
    /// # Errors
    /// See [`Document::set_elevation_height`].
    pub fn set_elevation_height(
        &mut self,
        id: &str,
        edge: Edge,
        height_m: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{HEIGHT_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, _| {
            d.set_elevation_height(id, edge, height_m)
        })
    }

    /// Links or splits the edges of elevation point `id`.
    ///
    /// # Errors
    /// See [`Document::set_elevation_linked`].
    pub fn set_elevation_linked(
        &mut self,
        id: &str,
        linked: bool,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_elevation_linked(id, linked))
    }

    /// Removes elevation point `id`.
    ///
    /// # Errors
    /// See [`Document::remove_elevation_point`].
    pub fn remove_elevation_point(&mut self, id: &str, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.remove_elevation_point(id))
    }
}

#[cfg(test)]
mod tests;
