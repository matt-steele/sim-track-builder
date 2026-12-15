//! Adapts the export settings to a user's layout before building: the start line
//! goes where the user put it on their start/finish straight, or else on the
//! straightest stretch; the grid and pit boxes are cut to what fits; and the grass
//! narrows for tight turns.

use super::error::ExportError;
use super::files::ExportSpec;
use crate::scene::{MarkerLayout, fit_grass_width, fit_markers, starting_at};
use crate::track::Centreline;

/// A start line chosen by the user (T-073): where it is and which markers fit there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StartAt {
    /// Lap distance of the start line, metres.
    pub distance_m: f64,
    /// The grid slots and pit boxes to place around it.
    pub markers: MarkerLayout,
}

/// The loop restarted at the start line, and `spec` with its grid slots, pit boxes
/// and grass fitted to the layout. The start line is `start` when given, else the
/// straightest stretch, holding as many markers as fit.
///
/// # Errors
/// [`ExportError::Scene`] if, with no `start`, no stretch is straight enough for even
/// one slot and box.
pub fn prepare_line(
    line: &Centreline,
    spec: &ExportSpec,
    start: Option<StartAt>,
) -> Result<(Centreline, ExportSpec), ExportError> {
    let wanted = MarkerLayout {
        grid_slots: spec.scene.grid_slots,
        pit_boxes: spec.scene.pit_boxes,
    };
    let (placed, markers) = match start {
        Some(at) => (starting_at(line, at.distance_m)?, at.markers),
        None => fit_markers(line, wanted, &spec.scene.grid)?,
    };
    let mut fitted = spec.clone();
    fitted.scene.grid_slots = markers.grid_slots;
    fitted.scene.pit_boxes = markers.pit_boxes;
    fitted.scene.grass_width_m = fit_grass_width(&placed, spec.scene.grass_width_m);
    Ok((placed, fitted))
}

#[cfg(test)]
mod tests;
