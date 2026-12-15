//! The curves that join the pit lane body to the track: a smooth S from one pose
//! to another, reshaped by the user's blend points (T-039).
//!
//! The default curve is a cubic Hermite whose end tangents follow the two headings.
//! Each blend point says how far along that default curve it sits and how far to
//! its left it is pushed; the final curve passes through the ends and every pushed
//! point, with the ends' headings kept, so the lane always meets the track and the
//! body smoothly.

use super::spec::BlendPoint;
use crate::layout::{PlanPoint, Pose};

/// Spacing of the points a blend is drawn with, metres.
pub const BLEND_STEP_M: f64 = 0.5;

/// A unit direction in the plan.
type Dir = (f64, f64);

/// The unit direction of `heading`.
fn dir_of(heading: f64) -> Dir {
    (heading.cos(), heading.sin())
}

/// `v` scaled to unit length, or `fallback` when it has none.
fn unit(v: (f64, f64), fallback: Dir) -> Dir {
    let length = v.0.hypot(v.1);
    if length > f64::EPSILON {
        (v.0 / length, v.1 / length)
    } else {
        fallback
    }
}

/// Distance between two plan points.
fn distance(a: PlanPoint, b: PlanPoint) -> f64 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

/// The cubic Hermite from `p0` to `p1` with tangents `m0`, `m1` at `t` (0 to 1),
/// and its derivative there.
fn hermite(
    p0: PlanPoint,
    m0: (f64, f64),
    p1: PlanPoint,
    m1: (f64, f64),
    t: f64,
) -> (PlanPoint, (f64, f64)) {
    // Basis functions and their derivatives.
    let (t2, t3) = (t * t, t * t * t);
    let (h00, h10, h01, h11) = (
        2.0 * t3 - 3.0 * t2 + 1.0,
        t3 - 2.0 * t2 + t,
        -2.0 * t3 + 3.0 * t2,
        t3 - t2,
    );
    let (d00, d10, d01, d11) = (
        6.0 * t2 - 6.0 * t,
        3.0 * t2 - 4.0 * t + 1.0,
        -6.0 * t2 + 6.0 * t,
        3.0 * t2 - 2.0 * t,
    );
    let mix = |a: f64, ma: f64, b: f64, mb: f64, w: (f64, f64, f64, f64)| {
        w.0 * a + w.1 * ma + w.2 * b + w.3 * mb
    };
    let point = (
        mix(p0.0, m0.0, p1.0, m1.0, (h00, h10, h01, h11)),
        mix(p0.1, m0.1, p1.1, m1.1, (h00, h10, h01, h11)),
    );
    let slope = (
        mix(p0.0, m0.0, p1.0, m1.0, (d00, d10, d01, d11)),
        mix(p0.1, m0.1, p1.1, m1.1, (d00, d10, d01, d11)),
    );
    (point, slope)
}

/// One Hermite span whose tangents are the unit directions scaled by the span's chord.
fn span(a: PlanPoint, da: Dir, b: PlanPoint, db: Dir, t: f64) -> (PlanPoint, (f64, f64)) {
    let chord = distance(a, b);
    hermite(
        a,
        (da.0 * chord, da.1 * chord),
        b,
        (db.0 * chord, db.1 * chord),
        t,
    )
}

/// Where blend point `p` sits: on the default curve from `from` to `to`, pushed to its left.
#[must_use]
pub fn pushed(from: Pose, to: Pose, p: &BlendPoint) -> PlanPoint {
    let (a, b) = ((from.x, from.y), (to.x, to.y));
    let (at, slope) = span(a, dir_of(from.heading), b, dir_of(to.heading), p.along);
    let forward = unit(slope, dir_of(from.heading));
    (at.0 - forward.1 * p.offset_m, at.1 + forward.0 * p.offset_m)
}

/// The blend from `from` to `to` through `points`, as plan points about
/// [`BLEND_STEP_M`] apart, both ends included.
#[must_use]
pub fn blend_curve(from: Pose, to: Pose, points: &[BlendPoint]) -> Vec<PlanPoint> {
    // Step 1: the knots: the ends, and each blend point pushed off the default curve, in order.
    let mut sorted: Vec<&BlendPoint> = points.iter().collect();
    sorted.sort_by(|a, b| a.along.total_cmp(&b.along));
    let mut knots = vec![(from.x, from.y)];
    knots.extend(sorted.iter().map(|p| pushed(from, to, p)));
    knots.push((to.x, to.y));
    // Step 2: a direction at each knot: the headings at the ends, Catmull-Rom between.
    let last = knots.len() - 1;
    let dirs: Vec<Dir> = (0..=last)
        .map(|i| match i {
            0 => dir_of(from.heading),
            i if i == last => dir_of(to.heading),
            i => {
                let (p, n) = (knots[i - 1], knots[i + 1]);
                unit((n.0 - p.0, n.1 - p.1), dir_of(from.heading))
            }
        })
        .collect();
    // Step 3: sample each span about one step apart.
    let mut out = vec![knots[0]];
    for i in 0..last {
        let steps = (distance(knots[i], knots[i + 1]) / BLEND_STEP_M)
            .ceil()
            .max(1.0) as usize;
        out.extend((1..=steps).map(|k| {
            span(
                knots[i],
                dirs[i],
                knots[i + 1],
                dirs[i + 1],
                k as f64 / steps as f64,
            )
            .0
        }));
    }
    out
}

/// The blend point a map position stands for, on the blend from `from` to `to`: how far
/// along the default curve its nearest point is (0 to 1) and how far left of it, metres.
/// The inverse of [`pushed`], used to drag and add blend points.
#[must_use]
pub fn locate_on_blend(from: Pose, to: Pose, at: PlanPoint) -> (f64, f64) {
    // Step 1: the default curve, evenly spaced in its parameter.
    let (a, b) = ((from.x, from.y), (to.x, to.y));
    let (da, db) = (dir_of(from.heading), dir_of(to.heading));
    let steps = (distance(a, b) / BLEND_STEP_M).ceil().max(1.0) as usize;
    let curve: Vec<PlanPoint> = (0..=steps)
        .map(|k| span(a, da, b, db, k as f64 / steps as f64).0)
        .collect();
    // Step 2: the nearest point on the polyline, as a parameter.
    let (mut best_t, mut best_d) = (0.0, f64::INFINITY);
    for (k, w) in curve.windows(2).enumerate() {
        let (seg, rel) = (
            (w[1].0 - w[0].0, w[1].1 - w[0].1),
            (at.0 - w[0].0, at.1 - w[0].1),
        );
        let len2 = seg.0 * seg.0 + seg.1 * seg.1;
        let u = if len2 > 0.0 {
            ((rel.0 * seg.0 + rel.1 * seg.1) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let d = distance(at, (w[0].0 + seg.0 * u, w[0].1 + seg.1 * u));
        if d < best_d {
            (best_t, best_d) = ((k as f64 + u) / steps as f64, d);
        }
    }
    // Step 3: the sideways offset from that point, positive left of the curve's direction.
    let (point, slope) = span(a, da, b, db, best_t);
    let forward = unit(slope, da);
    (
        best_t,
        (at.1 - point.1) * forward.0 - (at.0 - point.0) * forward.1,
    )
}

/// The tightest radius along a polyline, metres, from each run of three points;
/// infinite for a straight line or fewer than three points.
#[must_use]
pub fn min_radius_m(points: &[PlanPoint]) -> f64 {
    points
        .windows(3)
        .map(|w| {
            // The circle through three points has radius abc / (4 * area).
            let (a, b, c) = (
                distance(w[0], w[1]),
                distance(w[1], w[2]),
                distance(w[0], w[2]),
            );
            let twice_area = ((w[1].0 - w[0].0) * (w[2].1 - w[0].1)
                - (w[1].1 - w[0].1) * (w[2].0 - w[0].0))
                .abs();
            if twice_area <= f64::EPSILON {
                f64::INFINITY
            } else {
                a * b * c / (2.0 * twice_area)
            }
        })
        .fold(f64::INFINITY, f64::min)
}

#[cfg(test)]
mod tests;
