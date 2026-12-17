//! Smooth plan-view curves: a curve through every knot whose position, direction and
//! curvature all change smoothly, so no knot shows as a step in the outline (a
//! Catmull-Rom curve is smooth only in direction, and its curvature jumps at each knot).
//! Each segment is a quintic Hermite piece, so the curve stays local: moving a knot
//! reshapes only the segments next to it. The parameter steps are `√chord` (the
//! centripetal spacing), so uneven knots never form cusps.

use crate::layout::PlanPoint;

/// Spacing of the samples along a boundary curve, metres (as the export's road frames).
pub const BOUNDARY_STEP_M: f64 = 1.0;
/// The exponent applied to chord lengths for the parameter steps.
const ALPHA: f64 = 0.5;
/// Smallest parameter step, so coincident knots never divide by zero.
const MIN_KNOT_STEP: f64 = 1e-9;

/// How much of a knot's estimated curvature the curve keeps. Any value gives a curve that
/// is smooth in curvature (both pieces at a knot share it); below one it stops a knot
/// beside a much shorter segment from swinging wide of its neighbours.
const CURVATURE_KEPT: f64 = 1.0;

/// Largest size of a knot's curvature term (metres per squared parameter step, which are
/// root-metres, so it is dimensionless): it keeps a knot between very unequal segments
/// from throwing the curve far past its neighbours.
const MAX_CURVATURE_TERM: f64 = 0.5;

/// A knot's position with its first and second derivatives over the parameter.
#[derive(Clone, Copy)]
struct Jet {
    /// Position.
    p: PlanPoint,
    /// First derivative.
    v: PlanPoint,
    /// Second derivative.
    a: PlanPoint,
}

/// Distance between two plan points, metres.
fn distance(a: PlanPoint, b: PlanPoint) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The parameter step between two knots: the chord to the power `ALPHA`.
fn step(a: PlanPoint, b: PlanPoint) -> f64 {
    distance(a, b).powf(ALPHA).max(MIN_KNOT_STEP)
}

/// The knot beyond an end: `next` mirrored through `end`.
fn phantom(end: PlanPoint, next: PlanPoint) -> PlanPoint {
    (2.0 * end.0 - next.0, 2.0 * end.1 - next.1)
}

/// A weighted sum of three points.
fn blend(w: [f64; 3], p: [PlanPoint; 3]) -> PlanPoint {
    (
        w[0] * p[0].0 + w[1] * p[1].0 + w[2] * p[2].0,
        w[0] * p[0].1 + w[1] * p[1].1 + w[2] * p[2].1,
    )
}

/// `p` scaled by `k`.
fn scaled(p: PlanPoint, k: f64) -> PlanPoint {
    (p.0 * k, p.1 * k)
}

/// `p` shortened to at most [`MAX_CURVATURE_TERM`] long.
fn capped(p: PlanPoint) -> PlanPoint {
    let len = p.0.hypot(p.1);
    if len > MAX_CURVATURE_TERM {
        scaled(p, MAX_CURVATURE_TERM / len)
    } else {
        p
    }
}

/// The derivatives at `mid` of the parabola through `before`, `mid` and `after`, which
/// lie `a` and `b` apart in the parameter.
fn jet_at(before: PlanPoint, mid: PlanPoint, after: PlanPoint, (a, b): (f64, f64)) -> Jet {
    let pts = [before, mid, after];
    let v = [-b / (a * (a + b)), (b - a) / (a * b), a / (b * (a + b))];
    let acc = [2.0 / (a * (a + b)), -2.0 / (a * b), 2.0 / (b * (a + b))];
    Jet {
        p: mid,
        v: blend(v, pts),
        a: capped(scaled(blend(acc, pts), CURVATURE_KEPT)),
    }
}

/// The quintic Hermite weights at `u` in `0..=1`: position, velocity and acceleration at
/// the start, then acceleration, velocity and position at the end.
fn weights(u: f64) -> [f64; 6] {
    let (u3, u4, u5) = (u.powi(3), u.powi(4), u.powi(5));
    [
        1.0 - 10.0 * u3 + 15.0 * u4 - 6.0 * u5,
        u - 6.0 * u3 + 8.0 * u4 - 3.0 * u5,
        0.5 * u * u - 1.5 * u3 + 1.5 * u4 - 0.5 * u5,
        0.5 * u3 - u4 + 0.5 * u5,
        -4.0 * u3 + 7.0 * u4 - 3.0 * u5,
        10.0 * u3 - 15.0 * u4 + 6.0 * u5,
    ]
}

/// The point at `u` along the piece from `from` to `to`, whose parameter span is `h`.
fn piece_point(from: Jet, to: Jet, h: f64, u: f64) -> PlanPoint {
    let w = weights(u);
    let at = |f: fn(PlanPoint) -> f64| {
        w[0] * f(from.p)
            + w[1] * h * f(from.v)
            + w[2] * h * h * f(from.a)
            + w[3] * h * h * f(to.a)
            + w[4] * h * f(to.v)
            + w[5] * f(to.p)
    };
    (at(|q| q.0), at(|q| q.1))
}

/// The jets of every knot and the parameter span of every segment.
fn jets(knots: &[PlanPoint]) -> (Vec<Jet>, Vec<f64>) {
    let last = knots.len() - 1;
    // Step 1: neighbours of each knot, with phantoms past the ends.
    let first_before = phantom(knots[0], knots[1]);
    let last_after = phantom(knots[last], knots[last - 1]);
    let spans: Vec<f64> = knots.windows(2).map(|w| step(w[0], w[1])).collect();
    // Step 2: a parabola through each knot and its two neighbours.
    let jets = (0..=last)
        .map(|i| {
            let before = if i == 0 { first_before } else { knots[i - 1] };
            let after = if i == last { last_after } else { knots[i + 1] };
            let a = if i == 0 { spans[0] } else { spans[i - 1] };
            let b = if i == last { spans[last - 1] } else { spans[i] };
            jet_at(before, knots[i], after, (a, b))
        })
        .collect();
    (jets, spans)
}

/// Samples of the smooth curve through `knots`, about `step_m` apart, starting at the
/// first knot and ending at the last. Also returns the index in the samples of each knot.
///
/// Fewer than two knots give the knots themselves.
#[must_use]
pub fn smooth_curve(knots: &[PlanPoint], step_m: f64) -> (Vec<PlanPoint>, Vec<usize>) {
    if knots.len() < 2 {
        return (knots.to_vec(), (0..knots.len()).collect());
    }
    let last = knots.len() - 1;
    let (jets, spans) = jets(knots);
    // Samples along each segment, no further apart than about one step.
    let mut points = Vec::new();
    let mut at_knot = Vec::with_capacity(knots.len());
    for i in 0..last {
        let count = (distance(knots[i], knots[i + 1]) / step_m).ceil().max(1.0) as usize;
        at_knot.push(points.len());
        points.extend(
            (0..count)
                .map(|k| piece_point(jets[i], jets[i + 1], spans[i], k as f64 / count as f64)),
        );
    }
    at_knot.push(points.len());
    points.push(knots[last]);
    (points, at_knot)
}

#[cfg(test)]
mod tests;
