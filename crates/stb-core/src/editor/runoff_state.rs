//! The editor's drivable area edits (ground model G 4/5): each one an undo step,
//! with a drag of one point or anchor, or repeated changes to one point's height,
//! merged into a single step. Area edits never change the layout, so like
//! elevation edits they skip the layout and racing line rebuild.

use super::document::EditError;
use super::runoff_edit::AreaEnd;
use super::state::Editor;
use crate::ground::{BoundaryPoint, SurfaceKind};
use crate::layout::Station;
use crate::pit::Side;

/// Merge key prefix for drags of one boundary point.
const POINT_KEY: &str = "runoff-point";
/// Merge key prefix for height changes of one boundary point.
const HEIGHT_KEY: &str = "runoff-height";
/// Merge key prefix for drags of one anchor.
const ANCHOR_KEY: &str = "runoff-anchor";

/// The name of an anchor in merge keys.
fn end_name(end: AreaEnd) -> &'static str {
    match end {
        AreaEnd::Start => "start",
        AreaEnd::End => "end",
    }
}

impl Editor {
    /// Adds an area on top of the others and returns its id.
    ///
    /// # Errors
    /// See [`super::Document::add_runoff_area`].
    pub fn add_runoff_area(
        &mut self,
        surface: SurfaceKind,
        side: Side,
        anchors: (Station, Station),
        points: Vec<BoundaryPoint>,
        now_ms: u64,
    ) -> Result<String, EditError> {
        self.apply_surface(None, now_ms, |d, layout| {
            d.add_runoff_area(surface, side, anchors, points, layout)
        })
    }

    /// Removes area `id`.
    ///
    /// # Errors
    /// See [`super::Document::remove_runoff_area`].
    pub fn remove_runoff_area(&mut self, id: &str, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.remove_runoff_area(id))
    }

    /// Renames area `id`.
    ///
    /// # Errors
    /// See [`super::Document::rename_runoff_area`].
    pub fn rename_runoff_area(
        &mut self,
        id: &str,
        name: &str,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.rename_runoff_area(id, name))
    }

    /// Changes what area `id` is made of.
    ///
    /// # Errors
    /// See [`super::Document::set_runoff_surface`].
    pub fn set_runoff_surface(
        &mut self,
        id: &str,
        surface: SurfaceKind,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_runoff_surface(id, surface))
    }

    /// Moves area `id` one place up or down the stack.
    ///
    /// # Errors
    /// See [`super::Document::shift_runoff_layer`].
    pub fn shift_runoff_layer(&mut self, id: &str, up: bool, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.shift_runoff_layer(id, up))
    }

    /// Slides an anchor of area `id`. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_runoff_anchor`].
    pub fn set_runoff_anchor(
        &mut self,
        id: &str,
        end: AreaEnd,
        at: Station,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{ANCHOR_KEY}:{id}:{}", end_name(end));
        self.apply_surface(Some(&key), now_ms, |d, layout| {
            d.set_runoff_anchor(id, end, at, layout)
        })
    }

    /// Inserts a boundary point into area `id` before point `index`.
    ///
    /// # Errors
    /// See [`super::Document::insert_runoff_point`].
    pub fn insert_runoff_point(
        &mut self,
        id: &str,
        index: usize,
        point: BoundaryPoint,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, layout| {
            d.insert_runoff_point(id, index, point, layout)
        })
    }

    /// Moves boundary point `index` of area `id`. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::move_runoff_point`].
    pub fn move_runoff_point(
        &mut self,
        id: &str,
        index: usize,
        (at, offset_m): (Station, f64),
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{POINT_KEY}:{id}:{index}");
        self.apply_surface(Some(&key), now_ms, |d, layout| {
            d.move_runoff_point(id, index, at, offset_m, layout)
        })
    }

    /// Sets the height offset of boundary point `index` of area `id`. Rapid changes
    /// (a slider or a 3D drag) make one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_runoff_height`].
    pub fn set_runoff_height(
        &mut self,
        id: &str,
        index: usize,
        height_offset_m: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{HEIGHT_KEY}:{id}:{index}");
        self.apply_surface(Some(&key), now_ms, |d, layout| {
            d.set_runoff_height(id, index, height_offset_m, layout)
        })
    }

    /// Removes boundary point `index` of area `id`.
    ///
    /// # Errors
    /// See [`super::Document::remove_runoff_point`].
    pub fn remove_runoff_point(
        &mut self,
        id: &str,
        index: usize,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, layout| {
            d.remove_runoff_point(id, index, layout)
        })
    }
}

#[cfg(test)]
mod tests;
