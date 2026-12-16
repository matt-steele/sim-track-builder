//! The clicked points as an even, smooth path: a centripetal Catmull-Rom spline through
//! every click (it never loops or cusps between uneven clicks), resampled at a fixed
//! step, with the heading at each sample unwrapped so it can be fitted as a line.

use std::f64::consts::{PI, TAU};

use crate::layout::PlanPoint;

/// Catmull-Rom knot exponent: 0.5 is the centripetal spline.
const KNOT_ALPHA: f64 = 0.5;
/// Spline points per metre of click span when drawing the dense path.
const DENSE_PER_M: f64 = 2.0;
/// Knot spacing below which two knots count as the same, so no span divides by zero.
const KNOT_EPSILON: f64 = 1e-9;

/// An even run of points along the traced road, with the heading at each.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Path {
    /// Points, `step_m` apart along the path. A closed path ends back at its first point.
    pub points: Vec<PlanPoint>,
    /// Heading at each point, radians counter-clockwise from east, without jumps of a turn.
    pub headings: Vec<f64>,
    /// Distance between neighbouring points, metres.
    pub step_m: f64,
}

/// Distance between two plan points, metres.
pub(super) fn distance(a: PlanPoint, b: PlanPoint) -> f64 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

/// The knot gap from `a` to `b` for the centripetal spline.
fn knot_gap(a: PlanPoint, b: PlanPoint) -> f64 {
    distance(a, b).powf(KNOT_ALPHA).max(KNOT_EPSILON)
}

/// Blends `a` (at knot `ta`) and `b` (at knot `tb`) for knot `t`.
fn lerp_at(a: PlanPoint, b: PlanPoint, ta: f64, tb: f64, t: f64) -> PlanPoint {
    let (wa, wb) = ((tb - t) / (tb - ta), (t - ta) / (tb - ta));
    (wa * a.0 + wb * b.0, wa * a.1 + wb * b.1)
}

/// The point a fraction `u` (0 to 1) of the way from `p[1]` to `p[2]` on the centripetal
/// Catmull-Rom spline through the four points `p` (Barry and Goldman's pyramid).
fn catmull_rom(p: [PlanPoint; 4], u: f64) -> PlanPoint {
    // Step 1: knots spaced by the square root of each chord.
    let t1 = knot_gap(p[0], p[1]);
    let t2 = t1 + knot_gap(p[1], p[2]);
    let t3 = t2 + knot_gap(p[2], p[3]);
    let t = t1 + u * (t2 - t1);
    // Step 2: three rounds of blending down to one point.
    let a1 = lerp_at(p[0], p[1], 0.0, t1, t);
    let a2 = lerp_at(p[1], p[2], t1, t2, t);
    let a3 = lerp_at(p[2], p[3], t2, t3, t);
    let b1 = lerp_at(a1, a2, 0.0, t2, t);
    let b2 = lerp_at(a2, a3, t1, t3, t);
    lerp_at(b1, b2, t1, t2, t)
}

/// The median distance between consecutive clicks, metres (0 for fewer than two).
pub(super) fn median_spacing(clicks: &[PlanPoint]) -> f64 {
    let mut gaps: Vec<f64> = clicks.windows(2).map(|w| distance(w[0], w[1])).collect();
    if gaps.is_empty() {
        return 0.0;
    }
    let middle = gaps.len() / 2;
    *gaps.select_nth_unstable_by(middle, f64::total_cmp).1
}

/// The clicks with runs closer together than `spacing_m` each replaced by their mean,
/// so a burst of dense clicks, each a little off the road's centre, averages out
/// instead of making the spline wobble. Clicks already that far apart are kept.
pub(super) fn thin_clicks(clicks: &[PlanPoint], spacing_m: f64) -> Vec<PlanPoint> {
    let mut thinned = Vec::with_capacity(clicks.len());
    let mut group: Vec<PlanPoint> = Vec::new();
    // A mean of the group's clicks.
    let mean = |group: &[PlanPoint]| {
        let n = group.len() as f64;
        let (x, y) = group
            .iter()
            .fold((0.0, 0.0), |(x, y), p| (x + p.0, y + p.1));
        (x / n, y / n)
    };
    for &click in clicks {
        // Step 1: a click far enough from the group's first ends the group.
        if group
            .first()
            .is_some_and(|&first| distance(first, click) >= spacing_m)
        {
            thinned.push(mean(&group));
            group.clear();
        }
        group.push(click);
    }
    // Step 2: the last group.
    if !group.is_empty() {
        thinned.push(mean(&group));
    }
    thinned
}

/// The four control points around span `i` (from click `i` to `i + 1`). A closed path
/// wraps; an open one mirrors its end clicks outward.
fn span_controls(clicks: &[PlanPoint], i: usize, closed: bool) -> [PlanPoint; 4] {
    let n = clicks.len();
    let mirror = |inner: PlanPoint, end: PlanPoint| (2.0 * end.0 - inner.0, 2.0 * end.1 - inner.1);
    if closed {
        return [0, 1, 2, 3].map(|k| clicks[(i + n + k - 1) % n]);
    }
    let before = if i == 0 {
        mirror(clicks[1], clicks[0])
    } else {
        clicks[i - 1]
    };
    let after = if i + 2 < n {
        clicks[i + 2]
    } else {
        mirror(clicks[n - 2], clicks[n - 1])
    };
    [before, clicks[i], clicks[i + 1], after]
}

/// The spline through `clicks` as a dense polyline (at least two clicks, no repeats).
/// A closed path's last point is its first again.
pub(super) fn dense_spline(clicks: &[PlanPoint], closed: bool) -> Vec<PlanPoint> {
    let spans = if closed {
        clicks.len()
    } else {
        clicks.len() - 1
    };
    let mut dense = vec![clicks[0]];
    for i in 0..spans {
        // Each span is cut finely enough for its length.
        let controls = span_controls(clicks, i, closed);
        let cuts = (distance(controls[1], controls[2]) * DENSE_PER_M)
            .ceil()
            .max(1.0) as usize;
        dense.extend((1..=cuts).map(|k| catmull_rom(controls, k as f64 / cuts as f64)));
    }
    dense
}

/// Points every `step_m` along `line`, ending at its last point (the final step may be a
/// little shorter or longer, so the steps stay even); the step actually used comes back too.
pub(super) fn resample(line: &[PlanPoint], step_m: f64) -> (Vec<PlanPoint>, f64) {
    // Step 1: the length, and an even step that fits it a whole number of times.
    let total: f64 = line.windows(2).map(|w| distance(w[0], w[1])).sum();
    let count = (total / step_m).round().max(1.0) as usize;
    let step = total / count as f64;
    // Step 2: walk the line, dropping a point each time a step's distance is reached.
    let (mut points, mut walked, mut next) = (vec![line[0]], 0.0, step);
    for w in line.windows(2) {
        let length = distance(w[0], w[1]);
        while next <= walked + length && points.len() < count {
            let f = (next - walked) / length;
            points.push((
                w[0].0 + f * (w[1].0 - w[0].0),
                w[0].1 + f * (w[1].1 - w[0].1),
            ));
            next += step;
        }
        walked += length;
    }
    points.push(line[line.len() - 1]);
    (points, step)
}

/// The heading at each point: the direction to the next point (the last point uses the
/// direction from the one before), unwrapped so it never jumps by a full turn.
pub(super) fn headings(points: &[PlanPoint]) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::with_capacity(points.len());
    for i in 0..points.len() {
        // Step 1: the raw direction of the step at this point.
        let (a, b) = if i + 1 < points.len() {
            (points[i], points[i + 1])
        } else {
            (points[i - 1], points[i])
        };
        let raw = (b.1 - a.1).atan2(b.0 - a.0);
        // Step 2: the nearest equivalent angle to the heading before it.
        let heading = match out.last() {
            Some(&previous) => previous + wrap(raw - previous),
            None => raw,
        };
        out.push(heading);
    }
    out
}

/// An angle brought into -π..π.
pub(super) fn wrap(angle: f64) -> f64 {
    angle - TAU * ((angle + PI) / TAU).floor()
}

/// The even path through `clicks` at about `step_m` spacing.
pub(super) fn trace_path(clicks: &[PlanPoint], closed: bool, step_m: f64) -> Path {
    let (points, step_m) = resample(&dense_spline(clicks, closed), step_m);
    let headings = headings(&points);
    Path {
        points,
        headings,
        step_m,
    }
}

#[cfg(test)]
mod tests;
