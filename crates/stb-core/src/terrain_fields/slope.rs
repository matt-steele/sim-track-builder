//! Slope and aspect from the height grid (Horn's 3 x 3 gradient).

use super::{FLAT_ASPECT_DEG, Field};
use crate::terrain::Heightfield;

/// Gradient below which a node counts as level, rise over run.
const LEVEL_GRADIENT: f64 = 1e-9;
/// Weight of the middle neighbour in Horn's gradient (the corners weigh 1).
const HORN_MIDDLE_WEIGHT: f64 = 2.0;
/// Sum of Horn's weights on one side of the 3 x 3 window.
const HORN_WEIGHT_SUM: f64 = 2.0 + HORN_MIDDLE_WEIGHT;

/// The height gradient at a node: metres of rise per metre toward east (+X) and toward
/// south (+Z; plan north is world -Z). Edge nodes take their inner neighbour's gradient.
#[must_use]
pub(super) fn gradient(ground: &Heightfield, col: usize, row: usize) -> (f64, f64) {
    // Read the 3 x 3 window around the node, clamped at the grid edge.
    let spec = ground.spec();
    // Edge nodes borrow their inner neighbour's window, so the slope is not halved there.
    let col = col.clamp(1, spec.cols.saturating_sub(2).max(1));
    let row = row.clamp(1, spec.rows.saturating_sub(2).max(1));
    let at = |dc: isize, dr: isize| {
        let c = col.saturating_add_signed(dc).min(spec.cols - 1);
        let r = row.saturating_add_signed(dr).min(spec.rows - 1);
        ground.height(c, r)
    };
    // Weighted east-minus-west and south-minus-north differences.
    let east = at(1, -1) + HORN_MIDDLE_WEIGHT * at(1, 0) + at(1, 1);
    let west = at(-1, -1) + HORN_MIDDLE_WEIGHT * at(-1, 0) + at(-1, 1);
    let south = at(-1, 1) + HORN_MIDDLE_WEIGHT * at(0, 1) + at(1, 1);
    let north = at(-1, -1) + HORN_MIDDLE_WEIGHT * at(0, -1) + at(1, -1);
    // Two window widths apart, the weights sum to `HORN_WEIGHT_SUM` on each side.
    let run = 2.0 * HORN_WEIGHT_SUM * spec.spacing_m;
    ((east - west) / run, (south - north) / run)
}

/// Slope (degrees from level) and aspect (compass bearing of the downhill side, degrees
/// clockwise from north, [`FLAT_ASPECT_DEG`] on level ground) at every node.
#[must_use]
pub fn slope_aspect(ground: &Heightfield) -> (Field, Field) {
    // One pass over the grid: gradient to angle and bearing.
    let spec = *ground.spec();
    let mut slope = Vec::with_capacity(spec.cols * spec.rows);
    let mut aspect = Vec::with_capacity(spec.cols * spec.rows);
    for row in 0..spec.rows {
        for col in 0..spec.cols {
            let (dx, dz) = gradient(ground, col, row);
            slope.push(dx.hypot(dz).atan().to_degrees() as f32);
            aspect.push(bearing(dx, dz));
        }
    }
    (Field::new(spec, slope), Field::new(spec, aspect))
}

/// The compass bearing a gradient faces downhill, degrees in 0..360.
fn bearing(dx: f64, dz: f64) -> f32 {
    // Downhill is (-dx east, +dz north); level ground faces nowhere.
    if dx.hypot(dz) < LEVEL_GRADIENT {
        return FLAT_ASPECT_DEG;
    }
    (-dx).atan2(dz).to_degrees().rem_euclid(360.0) as f32
}

#[cfg(test)]
mod tests;
