//! The editor's kerb edits (T-020): each one an undo step, with a drag of one kerb's
//! width, height or end merged into a single step. Kerb edits never change the
//! layout, so like elevation edits they skip the layout and racing line rebuild.

use super::document::EditError;
use super::kerbs::KerbEnd;
use super::state::Editor;
use crate::kerb::{
    KerbBands, KerbColours, KerbError, KerbProfile, ProfilePoint, Ribs, default_kerbs,
};
use crate::layout::Station;
use crate::pit::Side;

/// Merge key prefix for width changes of one kerb.
const WIDTH_KEY: &str = "kerb-width";
/// Merge key prefix for height changes of one kerb.
const HEIGHT_KEY: &str = "kerb-height";
/// Merge key prefix for edits of one kerb's colours.
const COLOURS_KEY: &str = "kerb-colours";
/// Merge key prefix for edits of one kerb's ribs.
const RIBS_KEY: &str = "kerb-ribs";
/// Merge key prefix for edits of one kerb's profile points.
const POINTS_KEY: &str = "kerb-points";
/// Merge key prefix for moves of one kerb's end.
const END_KEY: &str = "kerb-end";

impl Editor {
    /// The kerbs placed on the current layout's lap.
    ///
    /// # Errors
    /// [`KerbError`] for a kerb that does not fit the layout (an open layout's kerb
    /// that runs backwards).
    pub fn kerb_bands(&self) -> Result<KerbBands, KerbError> {
        let doc = self.document();
        KerbBands::resolve(doc.kerbs(), doc.ids(), self.layout())
    }

    /// The kerbs that fit the current layout, placed on its lap; the others are left
    /// out. Drivable areas start past these, in the map, the preview and the export.
    #[must_use]
    pub fn fitting_kerb_bands(&self) -> KerbBands {
        let doc = self.document();
        KerbBands::resolve_fitting(doc.kerbs(), doc.ids(), self.layout())
    }

    /// Replaces every kerb with the defaults for the current corners (an apex kerb
    /// inside and an exit kerb outside each); one undo step. Returns how many.
    ///
    /// # Errors
    /// [`EditError::BadField`] if the defaults do not fit (more corners than kerbs allow).
    pub fn place_default_kerbs(&mut self, now_ms: u64) -> Result<usize, EditError> {
        self.apply_surface(None, now_ms, |d, layout| {
            let kerbs = default_kerbs(layout, d.ids(), 1);
            let count = kerbs.len();
            d.set_kerbs(kerbs)?;
            Ok(count)
        })
    }

    /// Adds a kerb on `side` from `start` to `end`; returns its id.
    ///
    /// # Errors
    /// See [`super::Document::add_kerb`].
    pub fn add_kerb(
        &mut self,
        side: Side,
        (start, end): (Station, Station),
        now_ms: u64,
    ) -> Result<String, EditError> {
        self.apply_surface(None, now_ms, |d, _| d.add_kerb(side, start, end))
    }

    /// Sets kerb `id`'s width. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_kerb_width`].
    pub fn set_kerb_width(&mut self, id: &str, width_m: f64, now_ms: u64) -> Result<(), EditError> {
        let key = format!("{WIDTH_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, _| d.set_kerb_width(id, width_m))
    }

    /// Sets kerb `id`'s height. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_kerb_height`].
    pub fn set_kerb_height(
        &mut self,
        id: &str,
        height_m: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{HEIGHT_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, _| d.set_kerb_height(id, height_m))
    }

    /// Sets kerb `id`'s profile.
    ///
    /// # Errors
    /// See [`super::Document::set_kerb_profile`].
    pub fn set_kerb_profile(
        &mut self,
        id: &str,
        profile: KerbProfile,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_kerb_profile(id, profile))
    }

    /// Sets the points of kerb `id`'s cross profile (making it custom). Each edit is
    /// its own undo step, as a change of preset is.
    ///
    /// # Errors
    /// See [`super::Document::set_kerb_points`].
    pub fn set_kerb_points(
        &mut self,
        id: &str,
        points: Vec<ProfilePoint>,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{POINTS_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, _| d.set_kerb_points(id, points))
    }

    /// Gives kerb `id` ribs, or none. A drag of one rib number is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_kerb_ribs`].
    pub fn set_kerb_ribs(
        &mut self,
        id: &str,
        ribs: Option<Ribs>,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{RIBS_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, _| d.set_kerb_ribs(id, ribs))
    }

    /// Gives kerb `id` its own repeating colours, or the default pattern.
    ///
    /// # Errors
    /// See [`super::Document::set_kerb_colours`].
    pub fn set_kerb_colours(
        &mut self,
        id: &str,
        colours: Option<KerbColours>,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{COLOURS_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, _| d.set_kerb_colours(id, colours))
    }

    /// Moves kerb `id` to `side`.
    ///
    /// # Errors
    /// See [`super::Document::set_kerb_side`].
    pub fn set_kerb_side(&mut self, id: &str, side: Side, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_kerb_side(id, side))
    }

    /// Moves one end of kerb `id` to `to`. One drag of that end is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::move_kerb_end`].
    pub fn move_kerb_end(
        &mut self,
        id: &str,
        end: KerbEnd,
        to: Station,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{END_KEY}:{id}:{end:?}");
        self.apply_surface(Some(&key), now_ms, |d, _| d.move_kerb_end(id, end, to))
    }

    /// Removes kerb `id`.
    ///
    /// # Errors
    /// See [`super::Document::remove_kerb`].
    pub fn remove_kerb(&mut self, id: &str, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.remove_kerb(id))
    }
}

#[cfg(test)]
mod tests;
