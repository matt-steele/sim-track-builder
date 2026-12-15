//! Placing the start line on a chosen start/finish straight (T-073): the grid sits
//! behind the line and the pit boxes ahead of it, both inside the straight. The line
//! can be at a position the user dragged it to, or, by default, where the most
//! markers fit with the spare room shared evenly before and after.

use super::error::SceneError;
use super::markers::{MarkerLayout, marker_extent};
use crate::grid::GridShape;

/// The fewest markers a track can have: one grid slot and one pit box.
pub const SMALLEST_MARKERS: MarkerLayout = MarkerLayout {
    grid_slots: 1,
    pit_boxes: 1,
};

/// Where the start line sits on a straight and which markers fit around it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StraightFit {
    /// Distance of the start line from the straight's start, metres.
    pub line_m: f64,
    /// The grid slots and pit boxes that fit.
    pub markers: MarkerLayout,
}

/// The markers, up to `wanted` and placed in `shape`, that fit on a straight of
/// `length_m` with the start line at `line_m` along it (or at the best place when
/// `None`). A line too near an end for even one slot and one box is moved to the
/// nearest place that fits them.
/// Slots and boxes shrink together, so every car on the grid has a pit box.
///
/// # Errors
/// [`SceneError::StartTooShort`], holding the length one slot and one box need, when
/// the straight is shorter than that.
pub fn fit_on_straight(
    length_m: f64,
    line_m: Option<f64>,
    wanted: MarkerLayout,
    shape: &GridShape,
) -> Result<StraightFit, SceneError> {
    let (least_behind, least_ahead) = marker_extent(SMALLEST_MARKERS, shape);
    if length_m.is_nan() || length_m < least_behind + least_ahead {
        return Err(SceneError::StartTooShort(least_behind + least_ahead));
    }
    // A chosen line stays where the smallest grid and pits still fit.
    let line = line_m.map(|l| l.clamp(least_behind, length_m - least_ahead));
    for count in (1..=wanted.grid_slots.max(wanted.pit_boxes)).rev() {
        let markers = MarkerLayout {
            grid_slots: wanted.grid_slots.min(count),
            pit_boxes: wanted.pit_boxes.min(count),
        };
        let (behind, ahead) = marker_extent(markers, shape);
        let spare = length_m - behind - ahead;
        let line_m = match line {
            // The grid must fit before the line and the pits after it.
            Some(l) if behind <= l && ahead <= length_m - l => l,
            // Otherwise share the spare room evenly before and after.
            None if spare >= 0.0 => behind + spare / 2.0,
            // Too many for this line or straight: try one fewer.
            _ => continue,
        };
        return Ok(StraightFit { line_m, markers });
    }
    // One slot and one box always fit once the straight is long enough and the line is clamped.
    Ok(StraightFit {
        line_m: line.unwrap_or(least_behind),
        markers: SMALLEST_MARKERS,
    })
}

#[cfg(test)]
mod tests;
