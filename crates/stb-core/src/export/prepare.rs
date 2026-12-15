//! Adapts the export settings to a user's layout before building: the start line
//! goes on the straightest stretch, the grid and pit boxes are cut to what that
//! stretch holds, and the grass narrows for tight turns.

use super::error::ExportError;
use super::files::ExportSpec;
use crate::scene::{MarkerLayout, fit_grass_width, fit_markers};
use crate::track::Centreline;

/// The loop restarted on its straightest stretch (inside lap distances `within`, the
/// chosen start/finish straight, when given), and `spec` with its grid slots, pit
/// boxes and grass fitted to the layout.
///
/// # Errors
/// [`ExportError::Scene`] if no stretch is straight enough for even one slot and box.
pub fn prepare_line(
    line: &Centreline,
    spec: &ExportSpec,
    within: Option<(f64, f64)>,
) -> Result<(Centreline, ExportSpec), ExportError> {
    let layout = MarkerLayout {
        grid_slots: spec.scene.grid_slots,
        pit_boxes: spec.scene.pit_boxes,
    };
    let (placed, markers) = fit_markers(line, layout, within)?;
    let mut fitted = spec.clone();
    fitted.scene.grid_slots = markers.grid_slots;
    fitted.scene.pit_boxes = markers.pit_boxes;
    fitted.scene.grass_width_m = fit_grass_width(&placed, spec.scene.grass_width_m);
    Ok((placed, fitted))
}

#[cfg(test)]
mod tests;
