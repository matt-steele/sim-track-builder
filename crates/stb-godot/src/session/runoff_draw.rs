//! Making a drivable area from a curve drawn on the map (T-223): the clicks the user
//! made beside the track become an area whose ends join the nearest boundary.

use super::line::to_plan;
use super::runoff_edit::surface_kind;
use super::{Session, describe_error};

impl Session {
    /// Adds an area of surface `surface_name` from the open `curve` (map positions in
    /// the order they were clicked). Each end joins the track edge or the outer edge
    /// of another area, whichever is nearer; the new area goes under any it joins.
    /// Returns its id; one undo step.
    ///
    /// # Errors
    /// An unknown surface, or a curve that makes no area (too few points, a place off
    /// the track, or a boundary that does not fit), as text for the UI.
    pub fn add_runoff_curve_at(
        &mut self,
        surface_name: &str,
        curve: &[[f64; 2]],
    ) -> Result<String, String> {
        // Step 1: the surface and the clicks as plan points.
        let surface = surface_kind(surface_name)?;
        let plan: Vec<_> = curve.iter().map(|&at| to_plan(at)).collect();
        // Step 2: the editor places, joins and adds the area.
        let now = self.now();
        self.editor
            .add_runoff_curve(surface, &plan, now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
