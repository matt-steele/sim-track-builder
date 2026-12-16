//! Terrain curves in the document: their save field and the edits the editor offers
//! (start a curve, add, insert, move, raise and remove its points, set its flat top and
//! falloff, remove it). Curves are world positions, so removing elements or reversing
//! the track leaves them alone. Every edit checks the changed curve before keeping it,
//! so a refused edit changes nothing.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use crate::ground::{CURVE_ID_PREFIX, CurvePoint, TerrainCurve, check_curves};

/// Save field holding the terrain curves. The web app keeps it as an unknown field.
pub const TERRAIN_CURVES_FIELD: &str = "terrainCurves";

/// Takes the terrain curves out of a save's extra fields when they read and pass
/// [`check_curves`]. Otherwise the field stays in the extras untouched, so saving
/// writes it back as read.
pub(super) fn take_curves(extras: &mut Map<String, Value>) -> Vec<TerrainCurve> {
    // Read the field; any problem leaves it as an extra.
    let Some(value) = extras.get(TERRAIN_CURVES_FIELD) else {
        return Vec::new();
    };
    let Ok(curves) = serde_json::from_value::<Vec<TerrainCurve>>(value.clone()) else {
        return Vec::new();
    };
    if check_curves(&curves).is_err() {
        return Vec::new();
    }
    extras.remove(TERRAIN_CURVES_FIELD);
    curves
}

/// The error for an id that names no curve.
fn no_curve(id: &str) -> EditError {
    EditError::BadField(format!("there is no terrain curve {id}"))
}

/// The error for a point index past a curve's points.
fn no_point(id: &str, index: usize) -> EditError {
    EditError::BadField(format!("terrain curve {id} has no point {index}"))
}

impl Document {
    /// The terrain curves, in the order they were drawn.
    #[must_use]
    pub fn terrain_curves(&self) -> &[TerrainCurve] {
        &self.terrain_curves
    }

    /// Replaces every terrain curve at once (opening a file and tests).
    ///
    /// # Errors
    /// [`EditError::BadField`] when the list fails [`check_curves`]; nothing changes then.
    pub fn set_terrain_curves(&mut self, curves: Vec<TerrainCurve>) -> Result<(), EditError> {
        check_curves(&curves).map_err(EditError::BadField)?;
        self.terrain_curves = curves;
        Ok(())
    }

    /// Writes the terrain curves into a save, when there are any.
    pub(super) fn write_terrain_curves(&self, save: &mut Map<String, Value>) {
        // Leave the field out entirely when there are none, as for terrain points.
        if !self.terrain_curves.is_empty() {
            save.insert(TERRAIN_CURVES_FIELD.to_owned(), json!(self.terrain_curves));
        }
    }

    /// A fresh curve id: one past the largest `c<number>` in use.
    fn next_curve_id(&self) -> String {
        let used = self
            .terrain_curves
            .iter()
            .filter_map(|c| c.id.strip_prefix(CURVE_ID_PREFIX)?.parse::<u64>().ok());
        format!("{CURVE_ID_PREFIX}{}", used.max().unwrap_or(0) + 1)
    }

    /// Starts a terrain curve at `first` with a `top_width_m` flat top and `falloff_m`;
    /// returns its id.
    ///
    /// # Errors
    /// [`EditError::BadField`] for a bad value or when the track already has the most curves.
    pub fn add_terrain_curve(
        &mut self,
        first: CurvePoint,
        top_width_m: f64,
        falloff_m: f64,
    ) -> Result<String, EditError> {
        // Check the whole new list, so the count limit applies too.
        let id = self.next_curve_id();
        let mut curves = self.terrain_curves.clone();
        curves.push(TerrainCurve {
            id: id.clone(),
            points: vec![first],
            top_width_m,
            falloff_m,
        });
        self.set_terrain_curves(curves)?;
        Ok(id)
    }

    /// Runs `change` on a copy of curve `id` and keeps it if it still checks.
    fn edit_curve(
        &mut self,
        id: &str,
        change: impl FnOnce(&mut TerrainCurve) -> Result<(), EditError>,
    ) -> Result<(), EditError> {
        let index = self
            .terrain_curves
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| no_curve(id))?;
        let mut curve = self.terrain_curves[index].clone();
        change(&mut curve)?;
        curve
            .check()
            .map_err(|e| EditError::BadField(e.to_string()))?;
        self.terrain_curves[index] = curve;
        Ok(())
    }

    /// Inserts `point` into curve `id` before point `index` (its point count adds it at
    /// the end).
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id, an index past the end, or a point that
    /// makes the curve fail its checks.
    pub fn insert_curve_point(
        &mut self,
        id: &str,
        index: usize,
        point: CurvePoint,
    ) -> Result<(), EditError> {
        self.edit_curve(id, |c| {
            if index > c.points.len() {
                return Err(no_point(id, index));
            }
            c.points.insert(index, point);
            Ok(())
        })
    }

    /// Runs `change` on point `index` of curve `id`.
    fn edit_curve_point(
        &mut self,
        id: &str,
        index: usize,
        change: impl FnOnce(&mut CurvePoint),
    ) -> Result<(), EditError> {
        self.edit_curve(id, |c| {
            let point = c.points.get_mut(index).ok_or_else(|| no_point(id, index))?;
            change(point);
            Ok(())
        })
    }

    /// Moves point `index` of curve `id` to world (`x`, `z`).
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown curve or point, or a position the curve refuses.
    pub fn move_curve_point(
        &mut self,
        id: &str,
        index: usize,
        x: f64,
        z: f64,
    ) -> Result<(), EditError> {
        self.edit_curve_point(id, index, |p| (p.x, p.z) = (x, z))
    }

    /// Sets the height of point `index` of curve `id`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown curve or point, or a height out of range.
    pub fn set_curve_point_height(
        &mut self,
        id: &str,
        index: usize,
        height_m: f64,
    ) -> Result<(), EditError> {
        self.edit_curve_point(id, index, |p| p.height_m = height_m)
    }

    /// Removes point `index` of curve `id`. A curve keeps at least one point; remove the
    /// curve itself instead.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown curve or point, the curve's only point, or
    /// when its neighbours would end up too close together.
    pub fn remove_curve_point(&mut self, id: &str, index: usize) -> Result<(), EditError> {
        self.edit_curve(id, |c| {
            if index >= c.points.len() {
                return Err(no_point(id, index));
            }
            c.points.remove(index);
            Ok(())
        })
    }

    /// Sets curve `id`'s flat top and falloff widths, metres.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a width out of range.
    pub fn set_curve_shape(
        &mut self,
        id: &str,
        top_width_m: f64,
        falloff_m: f64,
    ) -> Result<(), EditError> {
        self.edit_curve(id, |c| {
            (c.top_width_m, c.falloff_m) = (top_width_m, falloff_m);
            Ok(())
        })
    }

    /// Removes terrain curve `id`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn remove_terrain_curve(&mut self, id: &str) -> Result<(), EditError> {
        let before = self.terrain_curves.len();
        self.terrain_curves.retain(|c| c.id != id);
        if self.terrain_curves.len() == before {
            return Err(no_curve(id));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
