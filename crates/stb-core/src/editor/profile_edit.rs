//! Editing profile slices in the document: add, slide, remove, pick a preset or a
//! pivot, and move, add or remove the points of a slice's cross-section. Every
//! edit checks its arguments first, so a refused edit changes nothing.

use super::document::{Document, EditError};
use super::elevation::lap_s;
use super::profile::{PROFILE_ID_PREFIX, ProfileShape, ProfileSlice};
use crate::layout::{Layout, Station};
use crate::surface::{
    MAX_PROFILE_HEIGHT, MIN_POINT_SPACING_U, Pivot, ProfileCurve, ProfilePoint, ProfilePreset,
};

/// Closest two profile slices may sit along the lap, metres, so the blend
/// between them never has to twist absurdly fast.
pub const MIN_SLICE_GAP_M: f64 = 1.0;

/// The error for an id that names no slice.
fn no_slice(id: &str) -> EditError {
    EditError::BadField(format!("there is no profile slice {id}"))
}

/// The error for a point index that is not on the slice, or an edge point that must stay.
fn bad_point() -> EditError {
    EditError::BadField("that profile point cannot be changed that way".to_owned())
}

impl Document {
    /// Index of the slice `id`.
    fn slice_index(&self, id: &str) -> Result<usize, EditError> {
        self.slices
            .iter()
            .position(|v| v.id == id)
            .ok_or_else(|| no_slice(id))
    }

    /// Checks `at` is on the track and at least [`MIN_SLICE_GAP_M`] from every
    /// other slice (`except` is the one being moved). Returns its lap distance.
    fn check_slice_place(
        &self,
        at: &Station,
        layout: &Layout,
        except: Option<&str>,
    ) -> Result<f64, EditError> {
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
            .slices
            .iter()
            .filter(|v| Some(v.id.as_str()) != except)
            .filter_map(|v| lap_s(&v.at, &self.ids, layout))
            .any(|other| gap(other) < MIN_SLICE_GAP_M);
        if crowded {
            return Err(EditError::BadField(format!(
                "profile slices must be at least {MIN_SLICE_GAP_M} m apart"
            )));
        }
        Ok(s)
    }

    /// A fresh slice id: one past the largest `v<number>` in use.
    fn next_slice_id(&self) -> String {
        let used = self
            .slices
            .iter()
            .filter_map(|v| v.id.strip_prefix(PROFILE_ID_PREFIX)?.parse::<u64>().ok());
        format!("{PROFILE_ID_PREFIX}{}", used.max().unwrap_or(0) + 1)
    }

    /// The shape of the slice nearest before lap distance `s` (wrapping on a
    /// circuit), or the default profile when there is none.
    fn shape_before(&self, s: f64, layout: &Layout) -> ProfileShape {
        // Distance back from `s` to each slice; the smallest wins.
        let back = |other: f64| {
            let d = s - other;
            if layout.closed {
                d.rem_euclid(layout.length_m)
            } else {
                d
            }
        };
        self.slices
            .iter()
            .filter_map(|v| lap_s(&v.at, &self.ids, layout).map(|o| (back(o), v)))
            .filter(|(d, _)| *d >= 0.0)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or_else(|| self.default_profile.clone(), |(_, v)| v.shape.clone())
    }

    /// Adds a slice at `at` with the shape of the slice before it (or the default
    /// profile), so a new slice holds the shape until it is changed; returns its id.
    ///
    /// # Errors
    /// [`EditError::BadField`] for a place off the track or too near another slice.
    pub fn add_profile_slice(&mut self, at: Station, layout: &Layout) -> Result<String, EditError> {
        let s = self.check_slice_place(&at, layout, None)?;
        let shape = self.shape_before(s, layout);
        let id = self.next_slice_id();
        self.slices.push(ProfileSlice {
            id: id.clone(),
            at,
            shape,
        });
        Ok(id)
    }

    /// Slides slice `id` to `at`, keeping its shape.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id, or a place off the track or too near another slice.
    pub fn move_profile_slice(
        &mut self,
        id: &str,
        at: Station,
        layout: &Layout,
    ) -> Result<(), EditError> {
        let index = self.slice_index(id)?;
        self.check_slice_place(&at, layout, Some(id))?;
        self.slices[index].at = at;
        Ok(())
    }

    /// Removes slice `id`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn remove_profile_slice(&mut self, id: &str) -> Result<(), EditError> {
        let index = self.slice_index(id)?;
        self.slices.remove(index);
        Ok(())
    }

    /// Gives slice `id` a preset's points, keeping its pivot.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn set_profile_preset(&mut self, id: &str, preset: ProfilePreset) -> Result<(), EditError> {
        let index = self.slice_index(id)?;
        self.slices[index].shape.points = preset.points();
        Ok(())
    }

    /// Pins slice `id` at `pivot`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn set_profile_pivot(&mut self, id: &str, pivot: Pivot) -> Result<(), EditError> {
        let index = self.slice_index(id)?;
        self.slices[index].shape.pivot = pivot;
        Ok(())
    }

    /// Gives slice `id` a copy of `shape`: its points and its pivot, so it draws the
    /// same cross-section as the slice the shape came from (copy and paste).
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a shape that does not build.
    pub fn set_profile_shape(&mut self, id: &str, shape: ProfileShape) -> Result<(), EditError> {
        let index = self.slice_index(id)?;
        if !shape.is_valid() {
            return Err(EditError::BadField(
                "that profile shape is not valid".to_owned(),
            ));
        }
        self.slices[index].shape = shape;
        Ok(())
    }

    /// Sets the default profile (used where there are no slices) to a preset.
    pub fn set_default_profile(&mut self, preset: ProfilePreset) {
        self.default_profile = ProfileShape::preset(preset);
    }

    /// Moves point `index` of slice `id` to `u` across and height `h` (both as on
    /// [`ProfilePoint`]). `u` is kept between its neighbours and the edge points
    /// stay on the edges; `h` is kept within [`MAX_PROFILE_HEIGHT`], so a drag never fails.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or point, or a value that is not a number.
    pub fn set_profile_point(
        &mut self,
        id: &str,
        index: usize,
        u: f64,
        h: f64,
    ) -> Result<(), EditError> {
        let slice = self.slice_index(id)?;
        if !(u.is_finite() && h.is_finite()) {
            return Err(bad_point());
        }
        let points = &mut self.slices[slice].shape.points;
        let last = points.len() - 1;
        if index > last {
            return Err(bad_point());
        }
        // Edge points keep their u; inner points stay apart from their neighbours.
        let u = if index == 0 || index == last {
            points[index].u
        } else {
            u.clamp(
                points[index - 1].u + MIN_POINT_SPACING_U,
                points[index + 1].u - MIN_POINT_SPACING_U,
            )
        };
        points[index] = ProfilePoint {
            u,
            h: h.clamp(-MAX_PROFILE_HEIGHT, MAX_PROFILE_HEIGHT),
        };
        Ok(())
    }

    /// Adds a point to slice `id` at `u`, on the slice's current curve so the shape
    /// is unchanged until it is dragged; returns the new point's index.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id, or a `u` off the road or too near another point.
    pub fn add_profile_point(&mut self, id: &str, u: f64) -> Result<usize, EditError> {
        let slice = self.slice_index(id)?;
        let shape = &self.slices[slice].shape;
        let index = shape.points.partition_point(|p| p.u < u);
        let fits = index > 0
            && index < shape.points.len()
            && u - shape.points[index - 1].u >= MIN_POINT_SPACING_U
            && shape.points[index].u - u >= MIN_POINT_SPACING_U;
        if !fits {
            return Err(EditError::BadField(
                "a profile point must be on the road and not too near another point".to_owned(),
            ));
        }
        // On the stored points' own curve (before pinning), so the shape is unchanged.
        // Edits only ever store valid shapes; a hand-made broken one gets a level point.
        let h = ProfileCurve::new(&shape.points, shape.pivot).map_or(0.0, |c| c.unpinned(u));
        self.slices[slice]
            .shape
            .points
            .insert(index, ProfilePoint { u, h });
        Ok(index)
    }

    /// Removes point `index` of slice `id`. The edge points stay.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or point, or an edge point.
    pub fn remove_profile_point(&mut self, id: &str, index: usize) -> Result<(), EditError> {
        let slice = self.slice_index(id)?;
        let points = &mut self.slices[slice].shape.points;
        if index == 0 || index + 1 >= points.len() {
            return Err(bad_point());
        }
        points.remove(index);
        Ok(())
    }

    /// Before main element `index` is removed, drops the slices on it, so they go
    /// in the same undo step as the element.
    pub(super) fn drop_slices_on(&mut self, index: usize) {
        let gone = &self.ids[index];
        self.slices.retain(|v| &v.at.element != gone);
    }

    /// After the elements were reversed: each slice keeps its place on its element,
    /// now measured from the other end, and every shape (the default too) is
    /// mirrored, so the road itself is unchanged.
    pub(super) fn reverse_slices(&mut self) {
        for slice in &mut self.slices {
            slice.at.fraction = 1.0 - slice.at.fraction;
            slice.shape = slice.shape.mirrored();
        }
        self.default_profile = self.default_profile.mirrored();
    }
}

#[cfg(test)]
mod tests;
