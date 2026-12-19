//! Editing a profile slice's cross-section in the session: presets, pivots, the
//! default profile, the curve editor's points, and the curve it draws.

use stb_core::editor::ProfileShape;
use stb_core::surface::{Pivot, ProfileCurve, ProfilePreset};

use super::profile::pivot_name;
use super::{Session, describe_error};

/// The pivots, by UI name, in the order the inspector lists them.
pub const PIVOT_NAMES: [&str; 3] = ["centre", "leftEdge", "rightEdge"];

/// The pivot with UI name `name`.
fn pivot_of(name: &str) -> Result<Pivot, String> {
    [Pivot::Centre, Pivot::LeftEdge, Pivot::RightEdge]
        .into_iter()
        .find(|p| pivot_name(*p) == name)
        .ok_or_else(|| format!("unknown pivot `{name}`"))
}

/// The preset with id `id`.
fn preset_of(id: &str) -> Result<ProfilePreset, String> {
    ProfilePreset::from_id(id).ok_or_else(|| format!("unknown profile preset `{id}`"))
}

impl Session {
    /// The presets as `(id, label)` pairs, in the order the inspector lists them.
    #[must_use]
    pub fn profile_presets() -> Vec<(&'static str, &'static str)> {
        ProfilePreset::ALL
            .iter()
            .map(|p| (p.id(), p.label()))
            .collect()
    }

    /// The shape of slice `id`, or `None` for an unknown id.
    pub(super) fn slice_shape(&self, id: &str) -> Option<&ProfileShape> {
        self.editor
            .document()
            .profile_slices()
            .iter()
            .find(|v| v.id == id)
            .map(|v| &v.shape)
    }

    /// Slice `id`'s points as `[u, h]` pairs, with `h` measured from the pivot (as the
    /// road sits on the baseline), left edge first. Empty for an unknown id.
    #[must_use]
    pub fn profile_points(&self, id: &str) -> Vec<[f64; 2]> {
        let Some(shape) = self.slice_shape(id) else {
            return Vec::new();
        };
        let offset = pivot_offset(shape);
        shape.points.iter().map(|p| [p.u, p.h - offset]).collect()
    }

    /// Slice `id`'s curve at `count` (at least 2) even steps across the road, as
    /// `[u, h]` pairs measured from the pivot. Empty for an unknown id.
    #[must_use]
    pub fn profile_curve(&self, id: &str, count: usize) -> Vec<[f64; 2]> {
        let Some(curve) = self
            .slice_shape(id)
            .and_then(|s| ProfileCurve::new(&s.points, s.pivot).ok())
        else {
            return Vec::new();
        };
        let steps = count.max(2) - 1;
        (0..=steps)
            .map(|k| {
                let u = -1.0 + 2.0 * k as f64 / steps as f64;
                [u, curve.height(u)]
            })
            .collect()
    }

    /// Gives slice `id` preset `preset_id`'s points.
    ///
    /// # Errors
    /// An unknown preset or a refused edit, as text.
    pub fn set_profile_preset(&mut self, id: &str, preset_id: &str) -> Result<(), String> {
        let (preset, now) = (preset_of(preset_id)?, self.now());
        self.editor
            .set_profile_preset(id, preset, now)
            .map_err(describe_error)
    }

    /// Pins slice `id` at the pivot named `pivot` (see [`PIVOT_NAMES`]).
    ///
    /// # Errors
    /// An unknown pivot or a refused edit, as text.
    pub fn set_profile_pivot(&mut self, id: &str, pivot: &str) -> Result<(), String> {
        let (pivot, now) = (pivot_of(pivot)?, self.now());
        self.editor
            .set_profile_pivot(id, pivot, now)
            .map_err(describe_error)
    }

    /// Copies slice `id`'s cross-section (points and pivot) to the clipboard.
    ///
    /// # Errors
    /// An unknown slice, as text.
    pub fn copy_profile_shape(&mut self, id: &str) -> Result<(), String> {
        let shape = self
            .slice_shape(id)
            .cloned()
            .ok_or_else(|| format!("there is no profile slice {id}"))?;
        self.presets.clipboard = Some(shape);
        Ok(())
    }

    /// Whether a cross-section has been copied and can be pasted.
    #[must_use]
    pub fn has_profile_clipboard(&self) -> bool {
        self.presets.clipboard.is_some()
    }

    /// Gives slice `id` the copied cross-section, as one undo step.
    ///
    /// # Errors
    /// Nothing copied yet, an unknown slice, or a refused edit, as text.
    pub fn paste_profile_shape(&mut self, id: &str) -> Result<(), String> {
        let shape = self
            .presets
            .clipboard
            .clone()
            .ok_or("copy a slice's curve first")?;
        let now = self.now();
        self.editor
            .set_profile_shape(id, shape, now)
            .map_err(describe_error)
    }

    /// Sets the default profile to preset `preset_id`.
    ///
    /// # Errors
    /// An unknown preset, as text.
    pub fn set_default_profile(&mut self, preset_id: &str) -> Result<(), String> {
        let (preset, now) = (preset_of(preset_id)?, self.now());
        self.editor.set_default_profile(preset, now);
        Ok(())
    }

    /// The default profile's preset id, or empty if it matches none.
    #[must_use]
    pub fn default_profile(&self) -> &'static str {
        self.editor
            .document()
            .default_profile()
            .matching_preset()
            .map_or("", ProfilePreset::id)
    }

    /// Moves point `index` of slice `id` to `u` and height `h` measured from the pivot
    /// (as [`profile_points`](Self::profile_points) gives them).
    ///
    /// # Errors
    /// An unknown slice or point, or a refused edit, as text.
    pub fn set_profile_point(
        &mut self,
        id: &str,
        index: usize,
        u: f64,
        h: f64,
    ) -> Result<(), String> {
        let offset = self
            .slice_shape(id)
            .map(pivot_offset)
            .ok_or_else(|| format!("there is no profile slice {id}"))?;
        let now = self.now();
        self.editor
            .set_profile_point(id, index, (u, h + offset), now)
            .map_err(describe_error)
    }

    /// Adds a point to slice `id` at `u`; returns its index.
    ///
    /// # Errors
    /// A refused edit, as text.
    pub fn add_profile_point(&mut self, id: &str, u: f64) -> Result<usize, String> {
        let now = self.now();
        self.editor
            .add_profile_point(id, u, now)
            .map_err(describe_error)
    }

    /// Removes point `index` of slice `id`.
    ///
    /// # Errors
    /// A refused edit, as text.
    pub fn remove_profile_point(&mut self, id: &str, index: usize) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_profile_point(id, index, now)
            .map_err(describe_error)
    }
}

/// The height of a shape's own curve at its pivot (0 for a shape that doesn't build).
fn pivot_offset(shape: &ProfileShape) -> f64 {
    // The difference between the unpinned and pinned curve is the same everywhere.
    ProfileCurve::new(&shape.points, shape.pivot).map_or(0.0, |c| c.unpinned(0.0) - c.height(0.0))
}

#[cfg(test)]
mod tests;
