//! The editor's map wall edits (T-278): each one an undo step, with a drag of one
//! point or one height merged into a single step. Free walls never change the layout,
//! so like terrain edits they skip the layout and racing line rebuild.

use super::document::EditError;
use super::state::Editor;
use crate::wall::{FreeWall, MapPoint, WallKind};

/// Merge key prefix for drags of one point of one wall.
const POINT_KEY: &str = "free-wall-point";
/// Merge key prefix for height changes of one wall.
const HEIGHT_KEY: &str = "free-wall-height";

impl Editor {
    /// The walls drawn by map points.
    #[must_use]
    pub fn free_walls(&self) -> &[FreeWall] {
        self.document().free_walls()
    }

    /// Adds a wall of `kind` along `points`; returns its id.
    ///
    /// # Errors
    /// See [`super::Document::add_free_wall`].
    pub fn add_free_wall(
        &mut self,
        kind: WallKind,
        points: Vec<MapPoint>,
        now_ms: u64,
    ) -> Result<String, EditError> {
        self.apply_surface(None, now_ms, |d, _| d.add_free_wall(kind, points))
    }

    /// Moves point `index` of wall `id`. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::move_free_point`].
    pub fn move_free_point(
        &mut self,
        id: &str,
        index: usize,
        to: MapPoint,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{POINT_KEY}:{id}:{index}");
        self.apply_surface(Some(&key), now_ms, |d, _| d.move_free_point(id, index, to))
    }

    /// Inserts a point as number `index` of wall `id`.
    ///
    /// # Errors
    /// See [`super::Document::insert_free_point`].
    pub fn insert_free_point(
        &mut self,
        id: &str,
        index: usize,
        at: MapPoint,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.insert_free_point(id, index, at))
    }

    /// Removes point `index` of wall `id`.
    ///
    /// # Errors
    /// See [`super::Document::remove_free_point`].
    pub fn remove_free_point(
        &mut self,
        id: &str,
        index: usize,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.remove_free_point(id, index))
    }

    /// Changes wall `id`'s kind (and so its height to the kind's default).
    ///
    /// # Errors
    /// See [`super::Document::set_free_wall_kind`].
    pub fn set_free_wall_kind(
        &mut self,
        id: &str,
        kind: WallKind,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_free_wall_kind(id, kind))
    }

    /// Sets wall `id`'s height. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_free_wall_height`].
    pub fn set_free_wall_height(
        &mut self,
        id: &str,
        height_m: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{HEIGHT_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, _| {
            d.set_free_wall_height(id, height_m)
        })
    }

    /// Removes wall `id`.
    ///
    /// # Errors
    /// See [`super::Document::remove_free_wall`].
    pub fn remove_free_wall(&mut self, id: &str, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.remove_free_wall(id))
    }
}

#[cfg(test)]
mod tests;
