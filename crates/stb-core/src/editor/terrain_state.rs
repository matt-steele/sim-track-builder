//! The editor's land terrain edits (ground model, L 1/4): each one an undo step,
//! with a drag of one point (moving it, or its height or radius slider) merged into
//! a single step. Terrain edits never change the layout, so like elevation edits they
//! skip the layout and racing line rebuild, which keeps live dragging cheap.

use super::document::EditError;
use super::state::Editor;

/// Merge key prefix for moves of one point.
const MOVE_KEY: &str = "terrain-move";
/// Merge key prefix for height changes of one point.
const HEIGHT_KEY: &str = "terrain-height";
/// Merge key prefix for radius changes of one point.
const RADIUS_KEY: &str = "terrain-radius";

impl Editor {
    /// Adds a terrain point at world (`x`, `z`) with `height_m` and `radius_m`;
    /// returns its id.
    ///
    /// # Errors
    /// See [`super::Document::add_terrain_point`].
    pub fn add_terrain_point(
        &mut self,
        (x, z): (f64, f64),
        height_m: f64,
        radius_m: f64,
        now_ms: u64,
    ) -> Result<String, EditError> {
        self.apply_surface(None, now_ms, |d, _| {
            d.add_terrain_point(x, z, height_m, radius_m)
        })
    }

    /// Moves terrain point `id` to world (`x`, `z`). One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::move_terrain_point`].
    pub fn move_terrain_point(
        &mut self,
        id: &str,
        (x, z): (f64, f64),
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{MOVE_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, _| d.move_terrain_point(id, x, z))
    }

    /// Sets the height of terrain point `id`. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_terrain_height`].
    pub fn set_terrain_height(
        &mut self,
        id: &str,
        height_m: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{HEIGHT_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, _| {
            d.set_terrain_height(id, height_m)
        })
    }

    /// Sets the radius of terrain point `id`. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_terrain_radius`].
    pub fn set_terrain_radius(
        &mut self,
        id: &str,
        radius_m: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{RADIUS_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, _| {
            d.set_terrain_radius(id, radius_m)
        })
    }

    /// Removes terrain point `id`.
    ///
    /// # Errors
    /// See [`super::Document::remove_terrain_point`].
    pub fn remove_terrain_point(&mut self, id: &str, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.remove_terrain_point(id))
    }
}

#[cfg(test)]
mod tests;
