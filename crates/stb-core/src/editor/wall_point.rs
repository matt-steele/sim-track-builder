//! Curve points on walls (T-022): the document edits that add, move, set the gap of
//! and remove a wall's points, and the editor's undoable versions of them. A point
//! is named by its index in the wall's list; a drag of one point is one undo step.
//! A refused edit changes nothing, like the other wall edits.

use super::document::{Document, EditError};
use super::state::Editor;
use crate::layout::{Layout, Station};
use crate::wall::WallPoint;

/// Merge key prefix for moves and gap changes of one curve point.
const POINT_KEY: &str = "wall-point";

/// The error for a point index the wall does not have.
fn no_point(id: &str, index: usize) -> EditError {
    EditError::BadField(format!("wall {id} has no curve point {index}"))
}

impl Document {
    /// Adds a curve point to wall `id` at `station` with gap `offset_m`; returns its index.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id, a station off this track, a point
    /// off the wall or too close to another, or too many points.
    pub fn add_wall_point(
        &mut self,
        id: &str,
        (station, offset_m): (Station, f64),
        layout: &Layout,
    ) -> Result<usize, EditError> {
        if !self.ids.contains(&station.element) {
            return Err(EditError::BadField(format!(
                "there is no element {}",
                station.element
            )));
        }
        let mut index = 0;
        self.edit_wall(id, layout, |w| {
            w.points.push(WallPoint::new(station, offset_m));
            index = w.points.len() - 1;
        })?;
        Ok(index)
    }

    /// Moves curve point `index` of wall `id` to `at`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or index, or a point that would not fit.
    pub fn move_wall_point(
        &mut self,
        id: &str,
        index: usize,
        at: Station,
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.point_edit(id, index, layout, |p| p.station = at)
    }

    /// Puts curve point `index` of wall `id` at `at` with gap `offset_m`, in one edit.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or index, or a point that would not fit.
    pub fn place_wall_point(
        &mut self,
        id: &str,
        index: usize,
        (at, offset_m): (Station, f64),
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.point_edit(id, index, layout, |p| {
            (p.station, p.offset_m) = (at, offset_m);
        })
    }

    /// Sets curve point `index` of wall `id` to gap `offset_m`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or index, or a gap out of range.
    pub fn set_wall_point_offset(
        &mut self,
        id: &str,
        index: usize,
        offset_m: f64,
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.point_edit(id, index, layout, |p| p.offset_m = offset_m)
    }

    /// Removes curve point `index` of wall `id`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or index.
    pub fn remove_wall_point(
        &mut self,
        id: &str,
        index: usize,
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.point_edit_list(id, index, layout, |points| {
            points.remove(index);
        })
    }

    /// Runs `change` on curve point `index` of wall `id`, keeping it if the wall still fits.
    fn point_edit(
        &mut self,
        id: &str,
        index: usize,
        layout: &Layout,
        change: impl FnOnce(&mut WallPoint),
    ) -> Result<(), EditError> {
        self.point_edit_list(id, index, layout, |points| change(&mut points[index]))
    }

    /// Runs `change` on wall `id`'s point list after checking `index` is in it.
    fn point_edit_list(
        &mut self,
        id: &str,
        index: usize,
        layout: &Layout,
        change: impl FnOnce(&mut Vec<WallPoint>),
    ) -> Result<(), EditError> {
        let count = self
            .walls
            .iter()
            .find(|w| w.id == id)
            .map(|w| w.points.len())
            .ok_or_else(|| super::wall::no_wall(id))?;
        if index >= count {
            return Err(no_point(id, index));
        }
        self.edit_wall(id, layout, |w| change(&mut w.points))
    }
}

impl Editor {
    /// Adds a curve point to wall `id` at centreline distance `s` with gap `offset_m`;
    /// returns its index.
    ///
    /// # Errors
    /// See [`Document::add_wall_point`].
    pub fn add_wall_point(
        &mut self,
        id: &str,
        (s, offset_m): (f64, f64),
        now_ms: u64,
    ) -> Result<usize, EditError> {
        let at = self.station_at_s(s)?;
        self.apply_surface(None, now_ms, |d, layout| {
            d.add_wall_point(id, (at, offset_m), layout)
        })
    }

    /// Moves curve point `index` of wall `id` to centreline distance `s`. One drag is
    /// one undo step.
    ///
    /// # Errors
    /// See [`Document::move_wall_point`].
    pub fn move_wall_point(
        &mut self,
        id: &str,
        index: usize,
        s: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let at = self.station_at_s(s)?;
        let key = format!("{POINT_KEY}:{id}:{index}:s");
        self.apply_surface(Some(&key), now_ms, |d, layout| {
            d.move_wall_point(id, index, at, layout)
        })
    }

    /// Puts curve point `index` of wall `id` at centreline distance `s` with gap
    /// `offset_m`. One drag is one undo step.
    ///
    /// # Errors
    /// See [`Document::place_wall_point`].
    pub fn place_wall_point(
        &mut self,
        id: &str,
        index: usize,
        (s, offset_m): (f64, f64),
        now_ms: u64,
    ) -> Result<(), EditError> {
        let at = self.station_at_s(s)?;
        let key = format!("{POINT_KEY}:{id}:{index}:place");
        self.apply_surface(Some(&key), now_ms, |d, layout| {
            d.place_wall_point(id, index, (at, offset_m), layout)
        })
    }

    /// Sets curve point `index` of wall `id`'s gap. One drag is one undo step.
    ///
    /// # Errors
    /// See [`Document::set_wall_point_offset`].
    pub fn set_wall_point_offset(
        &mut self,
        id: &str,
        index: usize,
        offset_m: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{POINT_KEY}:{id}:{index}:gap");
        self.apply_surface(Some(&key), now_ms, |d, layout| {
            d.set_wall_point_offset(id, index, offset_m, layout)
        })
    }

    /// Removes curve point `index` of wall `id`.
    ///
    /// # Errors
    /// See [`Document::remove_wall_point`].
    pub fn remove_wall_point(
        &mut self,
        id: &str,
        index: usize,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, layout| {
            d.remove_wall_point(id, index, layout)
        })
    }
}

#[cfg(test)]
mod tests;
