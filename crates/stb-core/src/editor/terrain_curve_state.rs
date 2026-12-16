//! The editor's terrain curve edits: each one an undo step, with a drag of one point
//! (moving it or its height slider) or of one curve's width sliders merged into a single
//! step. Like terrain points, curves never change the layout, so their edits skip the
//! layout and racing line rebuild, which keeps live dragging cheap.

use super::document::EditError;
use super::state::Editor;
use crate::ground::CurvePoint;

/// Merge key prefix for moves of one curve point.
const MOVE_KEY: &str = "curve-move";
/// Merge key prefix for height changes of one curve point.
const HEIGHT_KEY: &str = "curve-height";
/// Merge key prefix for flat top and falloff changes of one curve.
const SHAPE_KEY: &str = "curve-shape";

impl Editor {
    /// Starts a terrain curve at `first`; returns its id.
    ///
    /// # Errors
    /// See [`super::Document::add_terrain_curve`].
    pub fn add_terrain_curve(
        &mut self,
        first: CurvePoint,
        (top_width_m, falloff_m): (f64, f64),
        now_ms: u64,
    ) -> Result<String, EditError> {
        self.apply_surface(None, now_ms, |d, _| {
            d.add_terrain_curve(first, top_width_m, falloff_m)
        })
    }

    /// Inserts `point` into curve `id` before point `index`.
    ///
    /// # Errors
    /// See [`super::Document::insert_curve_point`].
    pub fn insert_curve_point(
        &mut self,
        id: &str,
        index: usize,
        point: CurvePoint,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.insert_curve_point(id, index, point))
    }

    /// Moves point `index` of curve `id` to world (`x`, `z`). One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::move_curve_point`].
    pub fn move_curve_point(
        &mut self,
        id: &str,
        index: usize,
        (x, z): (f64, f64),
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{MOVE_KEY}:{id}:{index}");
        self.apply_surface(Some(&key), now_ms, |d, _| {
            d.move_curve_point(id, index, x, z)
        })
    }

    /// Sets the height of point `index` of curve `id`. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_curve_point_height`].
    pub fn set_curve_point_height(
        &mut self,
        id: &str,
        index: usize,
        height_m: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{HEIGHT_KEY}:{id}:{index}");
        self.apply_surface(Some(&key), now_ms, |d, _| {
            d.set_curve_point_height(id, index, height_m)
        })
    }

    /// Removes point `index` of curve `id`.
    ///
    /// # Errors
    /// See [`super::Document::remove_curve_point`].
    pub fn remove_curve_point(
        &mut self,
        id: &str,
        index: usize,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.remove_curve_point(id, index))
    }

    /// Sets curve `id`'s flat top and falloff widths. One slider drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_curve_shape`].
    pub fn set_curve_shape(
        &mut self,
        id: &str,
        (top_width_m, falloff_m): (f64, f64),
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{SHAPE_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, _| {
            d.set_curve_shape(id, top_width_m, falloff_m)
        })
    }

    /// Removes terrain curve `id`.
    ///
    /// # Errors
    /// See [`super::Document::remove_terrain_curve`].
    pub fn remove_terrain_curve(&mut self, id: &str, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.remove_terrain_curve(id))
    }
}

#[cfg(test)]
mod tests;
