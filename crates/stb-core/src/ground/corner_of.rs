//! Which corner a drivable area belongs to (T-151): the lists name areas by corner,
//! so a 60-area track reads "Turn 3, Gravel trap" rather than 60 look-alike rows.

use crate::layout::{CornerFeature, Layout};

/// How far `s` is from the corner's stretch (zero inside it), metres, on a lap of
/// `length_m` when `closed` (the short way round) or along an open section.
fn gap_to(corner: &CornerFeature, s: f64, length_m: f64, closed: bool) -> f64 {
    // Step 1: the plain distance to the nearer end of the stretch.
    let plain = (corner.start_s - s).max(s - corner.end_s).max(0.0);
    if !closed {
        return plain;
    }
    // Step 2: on a lap the same place may be nearer through the start line.
    let shifted = |by: f64| {
        (corner.start_s + by - s)
            .max(s - corner.end_s - by)
            .max(0.0)
    };
    plain.min(shifted(length_m)).min(shifted(-length_m))
}

/// The number (counting from 1, in lap order) of the corner nearest centreline
/// distance `s`, or `None` for a layout with no corner. A tie goes to the earlier corner.
#[must_use]
pub fn corner_number(layout: &Layout, s: f64) -> Option<usize> {
    layout
        .corners
        .iter()
        .enumerate()
        .map(|(i, c)| (gap_to(c, s, layout.length_m, layout.closed), i))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, i)| i + 1)
}

#[cfg(test)]
mod tests;
