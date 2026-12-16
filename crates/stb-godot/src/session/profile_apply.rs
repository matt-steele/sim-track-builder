//! Applying a cross-section to a whole element in the session: a chosen preset,
//! or the camber a corner wants, with a ramp in and out (T-128, U-12).

use stb_core::editor::ProfileShape;
use stb_core::surface::ProfilePreset;

use super::{Session, describe_error};

impl Session {
    /// The id of element `index`, or why there is none.
    fn element_id_at(&self, index: usize) -> Result<String, String> {
        self.editor
            .document()
            .ids()
            .get(index)
            .cloned()
            .ok_or_else(|| format!("there is no element {}", index + 1))
    }

    /// Holds preset `preset_id` over element `index` (0-based) with a ramp of
    /// `ramp_m` metres either side; returns how many slices it laid.
    ///
    /// # Errors
    /// An unknown element or preset, a bad ramp, or a refused edit, as text.
    pub fn apply_profile_to_element(
        &mut self,
        index: usize,
        preset_id: &str,
        ramp_m: f64,
    ) -> Result<usize, String> {
        let id = self.element_id_at(index)?;
        let preset = ProfilePreset::from_id(preset_id)
            .ok_or_else(|| format!("unknown profile preset `{preset_id}`"))?;
        self.apply_shape(&id, &ProfileShape::preset(preset), ramp_m)
    }

    /// Banks corner `index` (0-based) into its turn with a ramp of `ramp_m` metres
    /// either side; returns how many slices it laid.
    ///
    /// # Errors
    /// A straight or unknown element, a bad ramp, or a refused edit, as text.
    pub fn camber_corner(&mut self, index: usize, ramp_m: f64) -> Result<usize, String> {
        let id = self.element_id_at(index)?;
        let preset = self
            .editor
            .document()
            .camber_preset_for(&id)
            .ok_or("only a corner can be cambered")?;
        self.apply_shape(&id, &ProfileShape::preset(preset), ramp_m)
    }

    /// Applies `shape` to element `id` as one undo step.
    fn apply_shape(
        &mut self,
        id: &str,
        shape: &ProfileShape,
        ramp_m: f64,
    ) -> Result<usize, String> {
        let now = self.now();
        self.editor
            .apply_profile_to_element(id, shape, ramp_m, now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
