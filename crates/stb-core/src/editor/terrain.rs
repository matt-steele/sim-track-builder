//! Land terrain points in the document (ground model, L 1/4): their save field and
//! the edits the editor offers (add, move, raise, resize, remove). Terrain points are
//! world positions, so removing elements or reversing the track leaves them alone.
//! Every edit checks its arguments first, so a refused edit changes nothing.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use crate::ground::{TERRAIN_ID_PREFIX, TerrainPoint, check_points};

/// Save field holding the terrain points, as in the design's JSON. The web app keeps
/// it as an unknown field.
pub const TERRAIN_FIELD: &str = "terrainPoints";

/// Takes the terrain points out of a save's extra fields when they read and pass
/// [`check_points`]. Otherwise the field stays in the extras untouched, so saving
/// writes it back as read.
pub(super) fn take_terrain(extras: &mut Map<String, Value>) -> Vec<TerrainPoint> {
    // Read the field; any problem leaves it as an extra.
    let Some(value) = extras.get(TERRAIN_FIELD) else {
        return Vec::new();
    };
    let Ok(points) = serde_json::from_value::<Vec<TerrainPoint>>(value.clone()) else {
        return Vec::new();
    };
    if check_points(&points).is_err() {
        return Vec::new();
    }
    extras.remove(TERRAIN_FIELD);
    points
}

/// The error for an id that names no terrain point.
fn no_point(id: &str) -> EditError {
    EditError::BadField(format!("there is no terrain point {id}"))
}

impl Document {
    /// The land terrain points, in the order they were added.
    #[must_use]
    pub fn terrain_points(&self) -> &[TerrainPoint] {
        &self.terrain
    }

    /// Replaces every terrain point at once (opening a file and tests).
    ///
    /// # Errors
    /// [`EditError::BadField`] when the list fails [`check_points`]; nothing changes then.
    pub fn set_terrain_points(&mut self, points: Vec<TerrainPoint>) -> Result<(), EditError> {
        check_points(&points).map_err(EditError::BadField)?;
        self.terrain = points;
        Ok(())
    }

    /// Writes the terrain points into a save, when there are any.
    pub(super) fn write_terrain(&self, save: &mut Map<String, Value>) {
        // Leave the field out entirely when there are none, as for the areas.
        if !self.terrain.is_empty() {
            save.insert(TERRAIN_FIELD.to_owned(), json!(self.terrain));
        }
    }

    /// A fresh terrain point id: one past the largest `t<number>` in use.
    fn next_terrain_id(&self) -> String {
        let used = self
            .terrain
            .iter()
            .filter_map(|p| p.id.strip_prefix(TERRAIN_ID_PREFIX)?.parse::<u64>().ok());
        format!("{TERRAIN_ID_PREFIX}{}", used.max().unwrap_or(0) + 1)
    }

    /// Adds a terrain point at world (`x`, `z`) with `height_m` and `radius_m`;
    /// returns its id.
    ///
    /// # Errors
    /// [`EditError::BadField`] for a bad value or when the track already has the most points.
    pub fn add_terrain_point(
        &mut self,
        x: f64,
        z: f64,
        height_m: f64,
        radius_m: f64,
    ) -> Result<String, EditError> {
        // Check the whole new list, so the count limit applies too.
        let id = self.next_terrain_id();
        let mut points = self.terrain.clone();
        points.push(TerrainPoint {
            id: id.clone(),
            x,
            z,
            height_m,
            radius_m,
        });
        self.set_terrain_points(points)?;
        Ok(id)
    }

    /// Runs `change` on a copy of terrain point `id` and keeps it if it still checks.
    fn edit_terrain_point(
        &mut self,
        id: &str,
        change: impl FnOnce(&mut TerrainPoint),
    ) -> Result<(), EditError> {
        let index = self
            .terrain
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| no_point(id))?;
        let mut point = self.terrain[index].clone();
        change(&mut point);
        point
            .check()
            .map_err(|e| EditError::BadField(e.to_string()))?;
        self.terrain[index] = point;
        Ok(())
    }

    /// Moves terrain point `id` to world (`x`, `z`).
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a position out of range.
    pub fn move_terrain_point(&mut self, id: &str, x: f64, z: f64) -> Result<(), EditError> {
        self.edit_terrain_point(id, |p| (p.x, p.z) = (x, z))
    }

    /// Sets the height of terrain point `id`'s bump.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a height out of range.
    pub fn set_terrain_height(&mut self, id: &str, height_m: f64) -> Result<(), EditError> {
        self.edit_terrain_point(id, |p| p.height_m = height_m)
    }

    /// Sets the radius of terrain point `id`'s bump.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a radius out of range.
    pub fn set_terrain_radius(&mut self, id: &str, radius_m: f64) -> Result<(), EditError> {
        self.edit_terrain_point(id, |p| p.radius_m = radius_m)
    }

    /// Removes terrain point `id`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn remove_terrain_point(&mut self, id: &str) -> Result<(), EditError> {
        let before = self.terrain.len();
        self.terrain.retain(|p| p.id != id);
        if self.terrain.len() == before {
            return Err(no_point(id));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
