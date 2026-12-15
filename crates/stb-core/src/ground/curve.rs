//! Centripetal Catmull-Rom curves in the plan view: a smooth curve through every
//! knot. The centripetal form (parameter steps of `√chord`) never forms cusps or
//! loops within a segment, so a boundary drawn through a few points stays tidy.

use crate::layout::PlanPoint;

/// Spacing of the samples along a boundary curve, metres (as the export's road frames).
pub const BOUNDARY_STEP_M: f64 = 1.0;
/// The centripetal exponent applied to chord lengths.
const ALPHA: f64 = 0.5;
/// Smallest parameter step, so coincident knots never divide by zero.
const MIN_KNOT_STEP: f64 = 1e-9;

/// Distance between two plan points, metres.
fn distance(a: PlanPoint, b: PlanPoint) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// `a` and `b` mixed: `a` at `t == ta`, `b` at `t == tb`.
fn mix(a: PlanPoint, b: PlanPoint, ta: f64, tb: f64, t: f64) -> PlanPoint {
    let k = (t - ta) / (tb - ta);
    (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)
}

/// The point at parameter `t` of the segment from `p[1]` to `p[2]`, with `p[0]` and
/// `p[3]` its neighbours (Barry and Goldman's pyramid).
fn segment_point(p: [PlanPoint; 4], t: f64) -> PlanPoint {
    // Knot parameters: each step is the chord length to the power ALPHA.
    let mut knots = [0.0; 4];
    for i in 1..4 {
        knots[i] = knots[i - 1] + distance(p[i - 1], p[i]).powf(ALPHA).max(MIN_KNOT_STEP);
    }
    let [t0, t1, t2, t3] = knots;
    let t = t1 + (t2 - t1) * t;
    // Three linear blends, then two, then one.
    let a1 = mix(p[0], p[1], t0, t1, t);
    let a2 = mix(p[1], p[2], t1, t2, t);
    let a3 = mix(p[2], p[3], t2, t3, t);
    let b1 = mix(a1, a2, t0, t2, t);
    let b2 = mix(a2, a3, t1, t3, t);
    mix(b1, b2, t1, t2, t)
}

/// The phantom knot beyond an end: `next` mirrored through `end`.
fn phantom(end: PlanPoint, next: PlanPoint) -> PlanPoint {
    (2.0 * end.0 - next.0, 2.0 * end.1 - next.1)
}

/// Samples of the curve through `knots`, about `step_m` apart, starting at the first
/// knot and ending at the last. Also returns the index in the samples of each knot.
///
/// Fewer than two knots give the knots themselves.
#[must_use]
pub fn catmull_rom(knots: &[PlanPoint], step_m: f64) -> (Vec<PlanPoint>, Vec<usize>) {
    if knots.len() < 2 {
        return (knots.to_vec(), (0..knots.len()).collect());
    }
    let last = knots.len() - 1;
    let mut points = Vec::new();
    let mut at_knot = Vec::with_capacity(knots.len());
    for i in 0..last {
        // Neighbours either side of the segment, with phantoms past the ends.
        let before = if i == 0 {
            phantom(knots[0], knots[1])
        } else {
            knots[i - 1]
        };
        let after = if i + 1 == last {
            phantom(knots[last], knots[last - 1])
        } else {
            knots[i + 2]
        };
        let quad = [before, knots[i], knots[i + 1], after];
        // Enough samples that none are further apart than about one step.
        let count = (distance(knots[i], knots[i + 1]) / step_m).ceil().max(1.0) as usize;
        at_knot.push(points.len());
        points.extend((0..count).map(|k| segment_point(quad, k as f64 / count as f64)));
    }
    at_knot.push(points.len());
    points.push(knots[last]);
    (points, at_knot)
}

#[cfg(test)]
mod tests;
