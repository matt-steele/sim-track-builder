//! Control rows of the line, and sampling them evenly by the line's own arc length (LINE-2).
//! A port of the web app's `core/line/line-sampler.ts`.

use std::f64::consts::TAU;

use super::bspline::evaluate;
use super::contract::LinePoint;

/// B-spline control rows for the line, one entry per control point in every vector.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct LineRows {
    /// East positions, metres.
    pub x: Vec<f64>,
    /// North positions, metres.
    pub y: Vec<f64>,
    /// Matching centreline distances, metres.
    pub track_s: Vec<f64>,
    /// Matching lateral offsets, metres.
    pub offset: Vec<f64>,
}

/// Dense evaluations per spline segment when measuring arc length.
pub(super) const SUBSTEPS: usize = 8;

impl LineRows {
    /// Rows of `n` zeros.
    pub fn zeros(n: usize) -> Self {
        Self {
            x: vec![0.0; n],
            y: vec![0.0; n],
            track_s: vec![0.0; n],
            offset: vec![0.0; n],
        }
    }

    /// Cumulative arc length at `u = k / SUBSTEPS` for every k.
    pub fn arc_lengths(&self) -> Vec<f64> {
        // Sum chord lengths between dense evaluations; chords this short match the arc closely.
        let count = (self.x.len() - 1) * SUBSTEPS;
        let mut lengths = vec![0.0; count + 1];
        let (mut px, mut py) = (evaluate(&self.x, 0.0).v, evaluate(&self.y, 0.0).v);
        for k in 1..=count {
            let u = k as f64 / SUBSTEPS as f64;
            let (qx, qy) = (evaluate(&self.x, u).v, evaluate(&self.y, u).v);
            lengths[k] = lengths[k - 1] + (qx - px).hypot(qy - py);
            (px, py) = (qx, qy);
        }
        lengths
    }

    /// The line point at spline parameter `u`, with arc length `s`, its heading kept
    /// within half a turn of `previous_heading` (`None` for the first point).
    pub fn point_at(&self, u: f64, s: f64, previous_heading: Option<f64>) -> LinePoint {
        // Step 1: position and its derivatives.
        let (x, y) = (evaluate(&self.x, u), evaluate(&self.y, u));
        // Step 2: heading from the tangent, unwrapped to stay close to the previous heading.
        let mut heading = y.d1.atan2(x.d1);
        if let Some(previous) = previous_heading {
            heading += TAU * ((previous - heading) / TAU).round();
        }
        // Step 3: signed curvature of a parametric curve: (x'y'' − y'x'') / |v|³.
        let speed = x.d1.hypot(y.d1);
        let curvature = if speed > 0.0 {
            (x.d1 * y.d2 - y.d1 * x.d2) / speed.powi(3)
        } else {
            0.0
        };
        LinePoint {
            x: x.v,
            y: y.v,
            s,
            track_s: evaluate(&self.track_s, u).v,
            offset_m: evaluate(&self.offset, u).v,
            heading,
            curvature,
        }
    }

    /// Samples the line evenly by arc length, about `target_step_m` apart (the spacing
    /// divides the length evenly). Returns the points and the line's length.
    pub fn sample(&self, target_step_m: f64) -> (Vec<LinePoint>, f64) {
        // Step 1: measure the line.
        let lengths = self.arc_lengths();
        let length_m = lengths[lengths.len() - 1];
        let count = ((length_m / target_step_m).ceil() as usize).max(1);
        // Step 2: place a point at every whole step of arc length.
        let mut points: Vec<LinePoint> = Vec::with_capacity(count + 1);
        let mut hint = 0;
        for i in 0..=count {
            let s = length_m * i as f64 / count as f64;
            let (u, index) = parameter_at(&lengths, s, hint);
            hint = index;
            points.push(self.point_at(u, s, points.last().map(|p| p.heading)));
        }
        (points, length_m)
    }
}

/// The spline parameter at arc length `target`, walking forward from table index `hint`.
/// Returns the parameter and the table index reached, so a sweep stays linear overall.
pub(super) fn parameter_at(lengths: &[f64], target: f64, hint: usize) -> (f64, usize) {
    // Walk forward to the interval holding the target, then interpolate inside it.
    let mut k = hint;
    while k + 2 < lengths.len() && lengths[k + 1] < target {
        k += 1;
    }
    let span = lengths[k + 1] - lengths[k];
    let t = if span > 0.0 {
        ((target - lengths[k]) / span).clamp(0.0, 1.0)
    } else {
        0.0
    };
    ((k as f64 + t) / SUBSTEPS as f64, k)
}

#[cfg(test)]
mod tests;
