//! Editing elevation points in the document (T-018): add, slide, raise, link and
//! remove. Every edit checks its arguments first, so a refused edit changes nothing.

use super::document::{Document, EditError};
use super::elevation::{ELEVATION_ID_PREFIX, ElevationPoint, lap_s};
use crate::layout::{Layout, Station};

/// Highest or lowest an edge may be set, metres. Far beyond any real circuit
/// (the tallest climbs are about 300 m), it only keeps numbers sane.
pub const MAX_ELEVATION_M: f64 = 2000.0;
/// Closest two elevation points may sit along the lap, metres, so the curve
/// between them never has to climb absurdly fast.
pub const MIN_POINT_GAP_M: f64 = 1.0;

/// Which edge of an elevation point a height edit sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// Both edges: the centre goes to the height and the banking is kept.
    Both,
    /// The left edge only (or both, while the edges are linked).
    Left,
    /// The right edge only (or both, while the edges are linked).
    Right,
}

/// The error for an id that names no elevation point.
fn no_point(id: &str) -> EditError {
    EditError::BadField(format!("there is no elevation point {id}"))
}

/// Checks a height is a usable number within [`MAX_ELEVATION_M`].
fn check_height(height_m: f64) -> Result<(), EditError> {
    // NaN fails the range test too.
    if (-MAX_ELEVATION_M..=MAX_ELEVATION_M).contains(&height_m) {
        Ok(())
    } else {
        Err(EditError::BadField(format!(
            "an elevation must be between -{MAX_ELEVATION_M} m and {MAX_ELEVATION_M} m"
        )))
    }
}

impl Document {
    /// Index of the elevation point `id`.
    fn elevation_index(&self, id: &str) -> Result<usize, EditError> {
        self.elevation
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| no_point(id))
    }

    /// Checks `at` is on an element of this document, within it, and at least
    /// [`MIN_POINT_GAP_M`] from every other point (`except` is the one being moved).
    fn check_place(
        &self,
        at: &Station,
        layout: &Layout,
        except: Option<&str>,
    ) -> Result<(), EditError> {
        // The station must resolve to a place on the lap.
        let off_track = || EditError::BadField("that place is not on the track".to_owned());
        if !(0.0..=1.0).contains(&at.fraction) {
            return Err(off_track());
        }
        let s = lap_s(at, &self.ids, layout).ok_or_else(off_track)?;
        // Measure gaps the short way round on a circuit.
        let gap = |other: f64| {
            let d = (s - other).abs();
            if layout.closed {
                d.min(layout.length_m - d)
            } else {
                d
            }
        };
        let crowded = self
            .elevation
            .iter()
            .filter(|p| Some(p.id.as_str()) != except)
            .filter_map(|p| lap_s(&p.at, &self.ids, layout))
            .any(|other| gap(other) < MIN_POINT_GAP_M);
        if crowded {
            return Err(EditError::BadField(format!(
                "elevation points must be at least {MIN_POINT_GAP_M} m apart"
            )));
        }
        Ok(())
    }

    /// A fresh elevation point id: one past the largest `h<number>` in use.
    fn next_elevation_id(&self) -> String {
        let used = self
            .elevation
            .iter()
            .filter_map(|p| p.id.strip_prefix(ELEVATION_ID_PREFIX)?.parse::<u64>().ok());
        format!("{ELEVATION_ID_PREFIX}{}", used.max().unwrap_or(0) + 1)
    }

    /// Adds a linked elevation point at `at` with both edges at `height_m`; returns its id.
    /// `layout` is this document's built layout.
    ///
    /// # Errors
    /// [`EditError::BadField`] for a place off the track or too near another point, or a bad height.
    pub fn add_elevation_point(
        &mut self,
        at: Station,
        height_m: f64,
        layout: &Layout,
    ) -> Result<String, EditError> {
        check_height(height_m)?;
        self.check_place(&at, layout, None)?;
        let id = self.next_elevation_id();
        self.elevation.push(ElevationPoint {
            id: id.clone(),
            at,
            left_m: height_m,
            right_m: height_m,
            linked: true,
            auto: false,
            hold_m: None,
            falloff_m: None,
        });
        Ok(id)
    }

    /// Slides elevation point `id` to `at`, keeping its heights.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id, or a place off the track or too near another point.
    pub fn move_elevation_point(
        &mut self,
        id: &str,
        at: Station,
        layout: &Layout,
    ) -> Result<(), EditError> {
        let index = self.elevation_index(id)?;
        self.check_place(&at, layout, Some(id))?;
        // A slid point is the user's now.
        self.elevation[index].at = at;
        self.elevation[index].auto = false;
        Ok(())
    }

    /// Sets a height of elevation point `id`; see [`Edge`] for which.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a bad height.
    pub fn set_elevation_height(
        &mut self,
        id: &str,
        edge: Edge,
        height_m: f64,
    ) -> Result<(), EditError> {
        let index = self.elevation_index(id)?;
        check_height(height_m)?;
        let point = &mut self.elevation[index];
        // An edited point is the user's now: a refit leaves it alone.
        point.auto = false;
        // Linked edges always move together; split edges move one at a time, or shift together.
        match (point.linked, edge) {
            (true, _) => (point.left_m, point.right_m) = (height_m, height_m),
            (false, Edge::Left) => point.left_m = height_m,
            (false, Edge::Right) => point.right_m = height_m,
            (false, Edge::Both) => {
                let shift = height_m - point.height_m();
                let (left, right) = (point.left_m + shift, point.right_m + shift);
                check_height(left).and(check_height(right))?;
                (point.left_m, point.right_m) = (left, right);
            }
        }
        Ok(())
    }

    /// Links or splits the edges of elevation point `id`. Linking levels both edges
    /// at their mean height; splitting keeps the heights.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn set_elevation_linked(&mut self, id: &str, linked: bool) -> Result<(), EditError> {
        let index = self.elevation_index(id)?;
        let point = &mut self.elevation[index];
        point.linked = linked;
        point.auto = false;
        if linked {
            let height = point.height_m();
            (point.left_m, point.right_m) = (height, height);
        }
        Ok(())
    }

    /// Removes elevation point `id`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn remove_elevation_point(&mut self, id: &str) -> Result<(), EditError> {
        let index = self.elevation_index(id)?;
        self.elevation.remove(index);
        Ok(())
    }

    /// Before main element `index` is removed, drops the elevation points on it, so
    /// they go in the same undo step as the element.
    pub(super) fn drop_elevation_on(&mut self, index: usize) {
        let gone = &self.ids[index];
        self.elevation.retain(|p| &p.at.element != gone);
    }

    /// After the elements were reversed: each point keeps its place on its element,
    /// now measured from the other end, and its left and right edges swap.
    pub(super) fn reverse_elevation(&mut self) {
        for point in &mut self.elevation {
            point.at.fraction = 1.0 - point.at.fraction;
            (point.left_m, point.right_m) = (point.right_m, point.left_m);
        }
    }
}

#[cfg(test)]
mod tests;
