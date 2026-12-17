//! Helpers for drawing an area as a curve (T-223): the drawn clicks are thinned so no
//! two sit closer than a boundary allows, and each end of the curve is joined to
//! whichever is nearest, the track edge or the outer edge of another area. Plain plan
//! geometry with no layout, so the editor does the placing.

use super::curve::{BOUNDARY_STEP_M, smooth_curve};
use crate::layout::PlanPoint;

/// Closest two clicks of a drawn curve may be, metres; a click nearer than this to the
/// one before it is dropped, so a double click never makes a boundary that is refused.
pub const MIN_CLICK_GAP_M: f64 = 1.0;
/// Fewest clicks that make a curve.
pub const MIN_CURVE_CLICKS: usize = 2;

/// Distance between two plan points, metres.
fn distance(a: PlanPoint, b: PlanPoint) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// `curve` without any click closer than [`MIN_CLICK_GAP_M`] to the click kept before it.
#[must_use]
pub fn thin_curve(curve: &[PlanPoint]) -> Vec<PlanPoint> {
    // Keep a click only when it is far enough from the last one kept.
    let mut kept: Vec<PlanPoint> = Vec::with_capacity(curve.len());
    for &click in curve {
        if kept
            .last()
            .is_none_or(|&last| distance(last, click) >= MIN_CLICK_GAP_M)
        {
            kept.push(click);
        }
    }
    kept
}

/// The point of `line` nearest `at` and its distance, or `None` for an empty line.
/// `line` is a row of samples, so the nearest sample is near enough.
#[must_use]
pub fn nearest_sample(line: &[PlanPoint], at: PlanPoint) -> Option<(PlanPoint, f64)> {
    line.iter()
        .map(|&p| (p, distance(p, at)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// An area's boundary curve through its `knots` (anchor, points, anchor) as samples
/// about [`BOUNDARY_STEP_M`] apart, the line another area's end may join.
#[must_use]
pub fn outer_edge(knots: &[PlanPoint]) -> Vec<PlanPoint> {
    smooth_curve(knots, BOUNDARY_STEP_M).0
}

#[cfg(test)]
mod tests;
