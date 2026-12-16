//! The editor's profile slice edits: each one an undo step, with drags of one
//! slice (or one of its points) merged into a single step. Like elevation edits
//! they never change the layout, so they skip the layout and racing line rebuild.

use super::document::EditError;
use super::profile::ProfileShape;
use super::state::Editor;
use crate::layout::Station;
use crate::surface::{CurveError, Pivot, ProfilePreset, ProfiledSurface};

/// Merge key prefix for slides of one slice.
const MOVE_KEY: &str = "profile-move";
/// Merge key prefix for drags of one point of one slice.
const POINT_KEY: &str = "profile-point";

impl Editor {
    /// The whole road surface on the current layout: elevation baseline plus profile.
    ///
    /// # Errors
    /// [`CurveError`] only for a layout too degenerate to hold distinct points.
    pub fn road_surface(&self) -> Result<ProfiledSurface, CurveError> {
        self.document().road_surface(self.layout())
    }

    /// Adds a profile slice at `at`; returns its id.
    ///
    /// # Errors
    /// See [`Document::add_profile_slice`](super::Document::add_profile_slice).
    pub fn add_profile_slice(&mut self, at: Station, now_ms: u64) -> Result<String, EditError> {
        self.apply_surface(None, now_ms, |d, layout| d.add_profile_slice(at, layout))
    }

    /// Adds a slice at `at` copying slice `id`'s shape; returns its id.
    ///
    /// # Errors
    /// See [`Document::duplicate_profile_slice`](super::Document::duplicate_profile_slice).
    pub fn duplicate_profile_slice(
        &mut self,
        id: &str,
        at: Station,
        now_ms: u64,
    ) -> Result<String, EditError> {
        self.apply_surface(None, now_ms, |d, layout| {
            d.duplicate_profile_slice(id, at, layout)
        })
    }

    /// Slides slice `id` to `at`. One drag is one undo step.
    ///
    /// # Errors
    /// See [`Document::move_profile_slice`](super::Document::move_profile_slice).
    pub fn move_profile_slice(
        &mut self,
        id: &str,
        at: Station,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{MOVE_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, layout| {
            d.move_profile_slice(id, at, layout)
        })
    }

    /// Removes slice `id`.
    ///
    /// # Errors
    /// See [`Document::remove_profile_slice`](super::Document::remove_profile_slice).
    pub fn remove_profile_slice(&mut self, id: &str, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.remove_profile_slice(id))
    }

    /// Gives slice `id` a preset's points.
    ///
    /// # Errors
    /// See [`Document::set_profile_preset`](super::Document::set_profile_preset).
    pub fn set_profile_preset(
        &mut self,
        id: &str,
        preset: ProfilePreset,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_profile_preset(id, preset))
    }

    /// Gives slice `id` a copy of `shape` (copy and paste).
    ///
    /// # Errors
    /// See [`Document::set_profile_shape`](super::Document::set_profile_shape).
    pub fn set_profile_shape(
        &mut self,
        id: &str,
        shape: ProfileShape,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_profile_shape(id, shape))
    }

    /// Pins slice `id` at `pivot`.
    ///
    /// # Errors
    /// See [`Document::set_profile_pivot`](super::Document::set_profile_pivot).
    pub fn set_profile_pivot(
        &mut self,
        id: &str,
        pivot: Pivot,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_profile_pivot(id, pivot))
    }

    /// Sets the default profile to a preset.
    pub fn set_default_profile(&mut self, preset: ProfilePreset, now_ms: u64) {
        // Infallible, so the result is always Ok.
        let _ = self.apply_surface(None, now_ms, |d, _| {
            d.set_default_profile(preset);
            Ok(())
        });
    }

    /// Moves point `index` of slice `id`. One drag of one point is one undo step.
    ///
    /// # Errors
    /// See [`Document::set_profile_point`](super::Document::set_profile_point).
    pub fn set_profile_point(
        &mut self,
        id: &str,
        index: usize,
        (u, h): (f64, f64),
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{POINT_KEY}:{id}:{index}");
        self.apply_surface(Some(&key), now_ms, |d, _| {
            d.set_profile_point(id, index, u, h)
        })
    }

    /// Adds a point to slice `id` at `u`; returns its index.
    ///
    /// # Errors
    /// See [`Document::add_profile_point`](super::Document::add_profile_point).
    pub fn add_profile_point(&mut self, id: &str, u: f64, now_ms: u64) -> Result<usize, EditError> {
        self.apply_surface(None, now_ms, |d, _| d.add_profile_point(id, u))
    }

    /// Removes point `index` of slice `id`.
    ///
    /// # Errors
    /// See [`Document::remove_profile_point`](super::Document::remove_profile_point).
    pub fn remove_profile_point(
        &mut self,
        id: &str,
        index: usize,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.remove_profile_point(id, index))
    }
}

#[cfg(test)]
mod tests;
