//! Adapts the export settings to a user's layout before building: the start line
//! goes where the user put it on their start/finish straight, or else on the
//! straightest stretch; the grid and pit boxes are cut to what fits; and the grass
//! narrows for tight turns.

use super::error::ExportError;
use super::files::ExportSpec;
use crate::grid::GridShape;
use crate::scene::{MarkerLayout, fit_grass_width, fit_markers_at, starting_at};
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
    let (distance, markers) = lap_start(line, wanted, &spec.scene.grid, start)?;
    let placed = starting_at(line, distance)?;
    let mut fitted = spec.clone();
    fitted.scene.grid_slots = markers.grid_slots;
    fitted.scene.pit_boxes = markers.pit_boxes;
    fitted.scene.grass_width_m = fit_grass_width(&placed, spec.scene.grass_width_m);
    Ok((placed, fitted))
}

/// Where the exported lap starts on `line`, as a lap distance, and the markers that
/// fit there: `start` when given, else the straightest stretch holding as many of
/// `wanted`, placed in `shape`, as fit. [`prepare_line`] restarts the loop here; the
/// 3D preview asks too, so it measures its road from the same place (T-175).
///
/// # Errors
/// [`ExportError::Scene`] if, with no `start`, no stretch is straight enough for even
/// one slot and box.
pub fn lap_start(
    line: &Centreline,
    wanted: MarkerLayout,
    shape: &GridShape,
    start: Option<StartAt>,
) -> Result<(f64, MarkerLayout), ExportError> {
    // The user's line wins; otherwise the straightest stretch that fits.
    match start {
        Some(at) => Ok((at.distance_m, at.markers)),
        None => Ok(fit_markers_at(line, wanted, shape)?),
    }
}

#[cfg(test)]
mod tests;
