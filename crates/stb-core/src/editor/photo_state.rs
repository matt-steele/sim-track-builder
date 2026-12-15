//! The editor's background photo edits (T-015): each one an undo step, with a drag
//! of one handle (move, turn or scale) or of the opacity slider merged into a single
//! step. The photo never changes the layout, so like terrain edits these skip the
//! layout and racing line rebuild. Undo snapshots share the image (see
//! [`ImageAsset`]), so a long history costs no extra copies of the pixels.

use super::document::EditError;
use super::state::Editor;
use crate::layout::{Layout, PlanPoint};
use crate::photo::{ImageAsset, PlanBox};

/// Merge key for one move drag.
const MOVE_KEY: &str = "photo-move";
/// Merge key for one turn drag.
const TURN_KEY: &str = "photo-turn";
/// Merge key for one scale drag.
const SCALE_KEY: &str = "photo-scale";
/// Merge key for one drag of the opacity slider.
const OPACITY_KEY: &str = "photo-opacity";

/// The plan box round both road edges of every layout sample, which a new photo is
/// sized to cover; `None` for a layout with no usable samples.
fn layout_box(layout: &Layout) -> Option<PlanBox> {
    // Each sample's edges sit half a width either side, square to its heading.
    PlanBox::around(layout.samples.iter().flat_map(|s| {
        let (sin, cos) = s.pose.heading.sin_cos();
        let (nx, ny) = (-sin * s.half_width, cos * s.half_width);
        [
            (s.pose.x + nx, s.pose.y + ny),
            (s.pose.x - nx, s.pose.y - ny),
        ]
    }))
}

impl Editor {
    /// Adds a background photo, or replaces the one there is, covering the track.
    /// `aspect` is the image's height over width.
    ///
    /// # Errors
    /// See [`super::Document::set_photo`].
    pub fn set_photo(
        &mut self,
        image: ImageAsset,
        aspect: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, layout| {
            d.set_photo(image, aspect, layout_box(layout))
        })
    }

    /// Removes the background photo.
    ///
    /// # Errors
    /// See [`super::Document::remove_photo`].
    pub fn remove_photo(&mut self, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.remove_photo())
    }

    /// Moves the photo's centre to plan point `centre`. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::move_photo`].
    pub fn move_photo(&mut self, centre: PlanPoint, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(Some(MOVE_KEY), now_ms, |d, _| d.move_photo(centre))
    }

    /// Turns the photo to `rotation_rad`. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::turn_photo`].
    pub fn turn_photo(&mut self, rotation_rad: f64, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(Some(TURN_KEY), now_ms, |d, _| d.turn_photo(rotation_rad))
    }

    /// Scales the photo to `width_m`. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::scale_photo`].
    pub fn scale_photo(&mut self, width_m: f64, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(Some(SCALE_KEY), now_ms, |d, _| d.scale_photo(width_m))
    }

    /// Scales the photo so marks `a` and `b` are `distance_m` apart (T-015).
    ///
    /// # Errors
    /// See [`super::Document::scale_photo_by_marks`].
    pub fn scale_photo_by_marks(
        &mut self,
        (a, b): (PlanPoint, PlanPoint),
        distance_m: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| {
            d.scale_photo_by_marks(a, b, distance_m)
        })
    }

    /// Sets the photo's opacity. One slider drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_photo_opacity`].
    pub fn set_photo_opacity(&mut self, opacity: f64, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(Some(OPACITY_KEY), now_ms, |d, _| {
            d.set_photo_opacity(opacity)
        })
    }

    /// Locks or unlocks the photo's placement.
    ///
    /// # Errors
    /// See [`super::Document::set_photo_locked`].
    pub fn set_photo_locked(&mut self, locked: bool, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_photo_locked(locked))
    }

    /// Hides or shows the photo.
    ///
    /// # Errors
    /// See [`super::Document::set_photo_hidden`].
    pub fn set_photo_hidden(&mut self, hidden: bool, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_photo_hidden(hidden))
    }
}

#[cfg(test)]
mod tests;
