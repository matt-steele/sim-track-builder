//! Adapts the export settings to a user's layout before building: the start line
//! goes on the straightest stretch and the grass narrows for tight turns.

use super::error::ExportError;
use super::files::ExportSpec;
use crate::scene::{MarkerLayout, fit_grass_width, start_on_straight};
use crate::track::Centreline;

/// The loop restarted on its straightest stretch, and `spec` with its grass fitted.
///
/// # Errors
/// [`ExportError::Scene`] if no stretch is straight enough for the grid and pits.
pub fn prepare_line(
    line: &Centreline,
    spec: &ExportSpec,
) -> Result<(Centreline, ExportSpec), ExportError> {
    let layout = MarkerLayout {
        grid_slots: spec.scene.grid_slots,
        pit_boxes: spec.scene.pit_boxes,
    };
    let placed = start_on_straight(line, layout)?;
    let mut fitted = spec.clone();
    fitted.scene.grass_width_m = fit_grass_width(&placed, spec.scene.grass_width_m);
    Ok((placed, fitted))
}

#[cfg(test)]
mod tests;
