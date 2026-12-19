//! Walls drawn by map points in the document (T-278): their save field and the edits
//! the editor offers (add, move, insert and remove a point, change kind and height,
//! remove). A free wall is world positions only, so removing elements or reversing the
//! track leaves it alone. Every edit checks its arguments first, so a refused edit
//! changes nothing.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use crate::wall::{
    FREE_WALL_ID_PREFIX, FreeWall, MAX_FREE_WALLS, MIN_FREE_POINTS, MapPoint, WallKind,
};

/// Save field holding the free walls. The web app keeps it as an unknown field.
pub const FREE_WALL_FIELD: &str = "freeWalls";

/// Takes the free walls out of a save's extra fields when they read, check and have
/// distinct ids. Otherwise the field stays in the extras untouched, so saving writes
/// it back as read.
pub(super) fn take_free_walls(extras: &mut Map<String, Value>) -> Vec<FreeWall> {
    // Read the field; any problem leaves it as an extra.
    let Some(value) = extras.get(FREE_WALL_FIELD) else {
        return Vec::new();
    };
    let Ok(list) = serde_json::from_value::<Vec<FreeWall>>(value.clone()) else {
        return Vec::new();
    };
    let mut ids: Vec<&str> = list.iter().map(|w| w.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    if list.len() > MAX_FREE_WALLS
        || ids.len() != list.len()
        || list.iter().any(|w| w.check().is_err())
    {
        return Vec::new();
    }
    extras.remove(FREE_WALL_FIELD);
    list
}

/// The error for an id that names no free wall.
fn no_free_wall(id: &str) -> EditError {
    EditError::BadField(format!("there is no map wall {id}"))
}

/// The error for a point number a wall does not have.
fn no_point(id: &str, index: usize) -> EditError {
    EditError::BadField(format!("map wall {id} has no point {index}"))
}

impl Document {
    /// The walls drawn by map points, in the order they were added.
    #[must_use]
    pub fn free_walls(&self) -> &[FreeWall] {
        &self.free_walls
    }

    /// Writes the free walls into a save, when there are any.
    pub(super) fn write_free_walls(&self, save: &mut Map<String, Value>) {
        // Leave the field out entirely when there are none, as for the walls.
        if !self.free_walls.is_empty() {
            save.insert(FREE_WALL_FIELD.to_owned(), json!(self.free_walls));
        }
    }

    /// A fresh id: one past the largest `f<number>` in use.
    fn next_free_wall_id(&self) -> String {
        let used = self
            .free_walls
            .iter()
            .filter_map(|w| w.id.strip_prefix(FREE_WALL_ID_PREFIX)?.parse::<u64>().ok());
        format!("{FREE_WALL_ID_PREFIX}{}", used.max().unwrap_or(0) + 1)
    }

    /// Adds a wall of `kind` along `points`, at the kind's default height; returns its id.
    ///
    /// # Errors
    /// [`EditError::BadField`] at the limit or for a line that does not check.
    pub fn add_free_wall(
        &mut self,
        kind: WallKind,
        points: Vec<MapPoint>,
    ) -> Result<String, EditError> {
        if self.free_walls.len() >= MAX_FREE_WALLS {
            return Err(EditError::BadField(format!(
                "a track can have at most {MAX_FREE_WALLS} map walls"
            )));
        }
        let wall = FreeWall::new(&self.next_free_wall_id(), kind, points);
        wall.check()
            .map_err(|e| EditError::BadField(e.to_string()))?;
        let id = wall.id.clone();
        self.free_walls.push(wall);
        Ok(id)
    }

    /// Runs `change` on a copy of free wall `id` and keeps it if it still checks.
    fn edit_free_wall(
        &mut self,
        id: &str,
        change: impl FnOnce(&mut FreeWall) -> Result<(), EditError>,
    ) -> Result<(), EditError> {
        let at = self
            .free_walls
            .iter()
            .position(|w| w.id == id)
            .ok_or_else(|| no_free_wall(id))?;
        let mut edited = self.free_walls[at].clone();
        change(&mut edited)?;
        edited
            .check()
            .map_err(|e| EditError::BadField(e.to_string()))?;
        self.free_walls[at] = edited;
        Ok(())
    }

    /// Moves point `index` of free wall `id` to `to`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown wall or point, or a line that would not check.
    pub fn move_free_point(
        &mut self,
        id: &str,
        index: usize,
        to: MapPoint,
    ) -> Result<(), EditError> {
        self.edit_free_wall(id, |w| {
            *w.points.get_mut(index).ok_or_else(|| no_point(id, index))? = to;
            Ok(())
        })
    }

    /// Inserts `at` as point number `index` of free wall `id` (`index` equal to the
    /// number of points adds it at the end).
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown wall, an `index` past the end, or a line
    /// that would not check.
    pub fn insert_free_point(
        &mut self,
        id: &str,
        index: usize,
        at: MapPoint,
    ) -> Result<(), EditError> {
        self.edit_free_wall(id, |w| {
            if index > w.points.len() {
                return Err(no_point(id, index));
            }
            w.points.insert(index, at);
            Ok(())
        })
    }

    /// Removes point `index` of free wall `id`; a wall keeps at least
    /// [`MIN_FREE_POINTS`] (remove the wall instead).
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown wall or point, or when too few would be left.
    pub fn remove_free_point(&mut self, id: &str, index: usize) -> Result<(), EditError> {
        self.edit_free_wall(id, |w| {
            if index >= w.points.len() {
                return Err(no_point(id, index));
            }
            if w.points.len() <= MIN_FREE_POINTS {
                return Err(EditError::BadField(format!(
                    "map wall {id} needs at least {MIN_FREE_POINTS} points; remove the wall instead"
                )));
            }
            w.points.remove(index);
            Ok(())
        })
    }

    /// Changes free wall `id` to `kind`, at that kind's default height.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn set_free_wall_kind(&mut self, id: &str, kind: WallKind) -> Result<(), EditError> {
        self.edit_free_wall(id, |w| {
            (w.kind, w.height_m) = (kind, kind.default_height_m());
            Ok(())
        })
    }

    /// Sets free wall `id`'s height, metres.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a height out of range.
    pub fn set_free_wall_height(&mut self, id: &str, height_m: f64) -> Result<(), EditError> {
        self.edit_free_wall(id, |w| {
            w.height_m = height_m;
            Ok(())
        })
    }

    /// Removes free wall `id`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn remove_free_wall(&mut self, id: &str) -> Result<(), EditError> {
        let before = self.free_walls.len();
        self.free_walls.retain(|w| w.id != id);
        if self.free_walls.len() == before {
            return Err(no_free_wall(id));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
