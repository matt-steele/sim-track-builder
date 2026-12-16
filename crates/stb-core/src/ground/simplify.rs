//! Simplifying a drivable area's boundary (T-130): a verge band is planned with a
//! boundary point every 8 m or so, far more than a straight stretch needs. These
//! are the pure measures the editor uses to decide which points can go without the
//! boundary moving visibly.

use crate::layout::PlanPoint;

/// Furthest the simplified boundary may stray from the original, metres.
pub const SIMPLIFY_TOLERANCE_M: f64 = 0.1;
/// Fewest boundary points a simplified area keeps, so it stays a shape.
pub const SIMPLIFY_MIN_POINTS: usize = 2;
/// A height offset closer to zero than this counts as none, metres.
pub const SIMPLIFY_FLAT_M: f64 = 1e-6;

/// Distance from `p` to the segment from `a` to `b`, metres.
fn segment_distance(p: PlanPoint, a: PlanPoint, b: PlanPoint) -> f64 {
    // Step 1: where along the segment the closest point falls, kept within its ends.
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length_sq = dx * dx + dy * dy;
    let t = if length_sq > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    // Step 2: the distance to that point.
    (p.0 - (a.0 + t * dx)).hypot(p.1 - (a.1 + t * dy))
}

/// The largest distance from any point of `reference` to the open polyline `trial`,
/// metres: how far the trial strays from the reference. Infinite for an empty trial.
#[must_use]
pub fn max_deviation_m(reference: &[PlanPoint], trial: &[PlanPoint]) -> f64 {
    if trial.len() < 2 {
        return f64::INFINITY;
    }
    // Each reference point is judged by its nearest trial segment.
    reference
        .iter()
        .map(|&p| {
            trial
                .windows(2)
                .map(|w| segment_distance(p, w[0], w[1]))
                .fold(f64::INFINITY, f64::min)
        })
        .fold(0.0, f64::max)
}

#[cfg(test)]
mod tests;
