//! Editing drivable off-track areas in the document (ground model G 4/5): add and
//! remove areas, rename them, change their surface and stacking, slide their anchors,
//! and add, move, raise and remove their boundary points.
//!
//! Every edit checks its arguments first, so a refused edit changes nothing. An edit
//! that would stop a buildable area from building (its boundary over the road, say)
//! is refused with the reason, so a drag stops at the last good place. An area that
//! already does not build (after a layout edit) takes any edit, so it can be mended
//! one point at a time.

use super::document::{Document, EditError};
use crate::ground::{
    AreaError, AreaOutline, BoundaryPoint, MAX_AREAS, RoadRef, RunoffArea, SurfaceKind, outline,
};
use crate::kerb::KerbBands;
use crate::layout::{Layout, Station};
use crate::pit::Side;

/// Prefix of area ids (`a1`, `a2`, ...).
pub const AREA_ID_PREFIX: &str = "a";
/// Longest name an area may have, in characters.
pub const MAX_AREA_NAME_CHARS: usize = 64;

/// One of an area's two anchors on the road edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AreaEnd {
    /// Where the boundary leaves the road.
    Start,
    /// Where it comes back.
    End,
}

/// The error for an id that names no area.
fn no_area(id: &str) -> EditError {
    EditError::BadField(format!("there is no area {id}"))
}

/// An area error as an edit error, with its one-line reason.
fn refused(error: &AreaError) -> EditError {
    EditError::BadField(error.to_string())
}

/// The next free area id in `areas`: one past the largest `a<number>`.
fn next_area_id(areas: &[RunoffArea]) -> String {
    let used = areas
        .iter()
        .filter_map(|a| a.id.strip_prefix(AREA_ID_PREFIX)?.parse::<u64>().ok());
    format!("{AREA_ID_PREFIX}{}", used.max().unwrap_or(0) + 1)
}

/// A starting name for a new area of `surface`: its label and the next number.
fn next_area_name(areas: &[RunoffArea], surface: SurfaceKind) -> String {
    let same = areas.iter().filter(|a| a.surface == surface).count();
    format!("{} {}", surface.label(), same + 1)
}

/// Area indexes from the bottom of the stack to the top: by layer, then list order
/// (the later area wins a tie, as in the triangulation).
pub(super) fn stack_order(areas: &[RunoffArea]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..areas.len()).collect();
    order.sort_by_key(|&i| (areas[i].layer, i));
    order
}

impl Document {
    /// Index of area `id`.
    pub(super) fn area_index(&self, id: &str) -> Result<usize, EditError> {
        self.runoff
            .iter()
            .position(|a| a.id == id)
            .ok_or_else(|| no_area(id))
    }

    /// Whether `area` builds on `layout` with this document's road heights and kerbs.
    fn area_builds(&self, area: &RunoffArea, layout: &Layout) -> Result<(), AreaError> {
        // A layout too degenerate for heights builds nothing, so nothing is refused for it.
        match self.area_outline(area, layout) {
            Some(built) => built.map(|_| ()),
            None => Ok(()),
        }
    }

    /// `area` resolved onto `layout` with this document's road heights and kerbs, or
    /// `None` when the layout is too degenerate for road heights.
    pub(super) fn area_outline(
        &self,
        area: &RunoffArea,
        layout: &Layout,
    ) -> Option<Result<AreaOutline, AreaError>> {
        let kerbs = KerbBands::resolve_fitting(&self.kerbs, &self.ids, layout);
        let surface = self.elevation_baseline(layout).ok()?;
        Some(outline(area, &self.ids, layout, &surface, &kerbs))
    }

    /// Runs `change` on a copy of area `id` and keeps it, unless it stops the area
    /// from building (see the module notes).
    pub(super) fn edit_area<T>(
        &mut self,
        id: &str,
        layout: &Layout,
        change: impl FnOnce(&mut RunoffArea) -> Result<T, EditError>,
    ) -> Result<T, EditError> {
        let index = self.area_index(id)?;
        let mut area = self.runoff[index].clone();
        let out = change(&mut area)?;
        let built = self.area_builds(&self.runoff[index], layout).is_ok();
        if built && let Err(error) = self.area_builds(&area, layout) {
            return Err(refused(&error));
        }
        self.runoff[index] = area;
        Ok(out)
    }

    /// Adds an area of `surface` on `side` of the track from `start` to `end` with
    /// boundary `points`, on top of every other area. Returns its id.
    ///
    /// # Errors
    /// [`EditError::BadField`] with [`MAX_AREAS`] already, a station off this track,
    /// or an area that does not build (with the reason).
    pub fn add_runoff_area(
        &mut self,
        surface: SurfaceKind,
        side: Side,
        (start, end): (Station, Station),
        points: Vec<BoundaryPoint>,
        layout: &Layout,
    ) -> Result<String, EditError> {
        if self.runoff.len() >= MAX_AREAS {
            return Err(EditError::BadField(format!(
                "a track may have at most {MAX_AREAS} areas"
            )));
        }
        let area = RunoffArea {
            id: next_area_id(&self.runoff),
            name: next_area_name(&self.runoff, surface),
            surface,
            layer: self.runoff.iter().map(|a| a.layer).max().unwrap_or(0) + 1,
            road: RoadRef::Track,
            side,
            start,
            end,
            points,
        };
        self.area_builds(&area, layout).map_err(|e| refused(&e))?;
        let id = area.id.clone();
        let mut areas = self.runoff.clone();
        areas.push(area);
        self.set_runoff_areas(areas)?;
        Ok(id)
    }

    /// Removes area `id`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn remove_runoff_area(&mut self, id: &str) -> Result<(), EditError> {
        let index = self.area_index(id)?;
        self.runoff.remove(index);
        Ok(())
    }

    /// Renames area `id`; surrounding spaces are dropped.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id, or an empty or over-long name.
    pub fn rename_runoff_area(&mut self, id: &str, name: &str) -> Result<(), EditError> {
        let index = self.area_index(id)?;
        let name = name.trim();
        if name.is_empty() || name.chars().count() > MAX_AREA_NAME_CHARS {
            return Err(EditError::BadField(format!(
                "an area's name needs 1 to {MAX_AREA_NAME_CHARS} characters"
            )));
        }
        name.clone_into(&mut self.runoff[index].name);
        Ok(())
    }

    /// Changes what area `id` is made of.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn set_runoff_surface(&mut self, id: &str, surface: SurfaceKind) -> Result<(), EditError> {
        let index = self.area_index(id)?;
        self.runoff[index].surface = surface;
        Ok(())
    }

    /// Moves area `id` one place up the stack (`up`) or down it, swapping with its
    /// neighbour; layers are then numbered 1, 2, 3 ... from the bottom. Nothing
    /// happens at the top or bottom.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn shift_runoff_layer(&mut self, id: &str, up: bool) -> Result<(), EditError> {
        let index = self.area_index(id)?;
        let mut order = stack_order(&self.runoff);
        let place = order.iter().position(|&i| i == index).unwrap_or(0);
        let other = if up { place + 1 } else { place.wrapping_sub(1) };
        if other >= order.len() {
            return Ok(());
        }
        order.swap(place, other);
        for (layer, &i) in (1..).zip(&order) {
            self.runoff[i].layer = layer;
        }
        Ok(())
    }

    /// Slides anchor `end` of area `id` to `at` on the road edge.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a refused place.
    pub fn set_runoff_anchor(
        &mut self,
        id: &str,
        end: AreaEnd,
        at: Station,
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.check_station(&at)?;
        self.edit_area(id, layout, |area| {
            match end {
                AreaEnd::Start => area.start = at,
                AreaEnd::End => area.end = at,
            }
            Ok(())
        })
    }

    /// Inserts `point` into area `id`'s boundary before point `index` (the point
    /// count adds it at the end).
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id, an index past the end, or a refused point.
    pub fn insert_runoff_point(
        &mut self,
        id: &str,
        index: usize,
        point: BoundaryPoint,
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.check_station(&point.at)?;
        self.edit_area(id, layout, |area| {
            if index > area.points.len() {
                return Err(no_point(index));
            }
            area.points.insert(index, point);
            check_count(area)
        })
    }

    /// Moves boundary point `index` of area `id` to `at`, `offset_m` out from the edge.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or point, or a refused place.
    pub fn move_runoff_point(
        &mut self,
        id: &str,
        index: usize,
        at: Station,
        offset_m: f64,
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.check_station(&at)?;
        self.edit_area(id, layout, |area| {
            let point = area.points.get_mut(index).ok_or_else(|| no_point(index))?;
            (point.at, point.offset_m) = (at, offset_m);
            check_count(area)
        })
    }

    /// Sets boundary point `index` of area `id` to `height_offset_m` above (or below)
    /// its default height.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or point, or an offset out of range.
    pub fn set_runoff_height(
        &mut self,
        id: &str,
        index: usize,
        height_offset_m: f64,
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.edit_area(id, layout, |area| {
            let point = area.points.get_mut(index).ok_or_else(|| no_point(index))?;
            point.height_offset_m = height_offset_m;
            check_count(area)
        })
    }

    /// Removes boundary point `index` of area `id`. The last point cannot go: remove
    /// the area instead.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or point, or the area's last point.
    pub fn remove_runoff_point(
        &mut self,
        id: &str,
        index: usize,
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.edit_area(id, layout, |area| {
            if index >= area.points.len() {
                return Err(no_point(index));
            }
            area.points.remove(index);
            check_count(area)
        })
    }

    /// Checks `at` sits on an element of this track, 0 to 1 along it.
    fn check_station(&self, at: &Station) -> Result<(), EditError> {
        if self.ids.contains(&at.element) && (0.0..=1.0).contains(&at.fraction) {
            Ok(())
        } else {
            Err(EditError::BadField(
                "that place is not on the track".to_owned(),
            ))
        }
    }
}

/// The error for a point index an area does not have.
fn no_point(index: usize) -> EditError {
    EditError::BadField(format!("the area has no point {}", index + 1))
}

/// Checks `area`'s numbers (point count, offsets, heights) whether or not it builds,
/// so even a broken area never holds an unusable value.
fn check_count(area: &RunoffArea) -> Result<(), EditError> {
    match crate::ground::check_numbers(area) {
        Ok(()) => Ok(()),
        Err(error) => Err(refused(&error)),
    }
}

#[cfg(test)]
mod tests;
