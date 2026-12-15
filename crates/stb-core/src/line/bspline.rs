//! Uniform cubic B-spline through a row of control values (LINE-2).
//!
//! A uniform cubic B-spline has continuous position, slope and curvature
//! everywhere, so a line built from it has no kinks at handles or element joins.
//! A port of the web app's `core/line/bspline.ts`.

/// Value and first two derivatives of a spline at one parameter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct SplineValue {
    /// Value.
    pub v: f64,
    /// First derivative with respect to the parameter.
    pub d1: f64,
    /// Second derivative with respect to the parameter.
    pub d2: f64,
}

/// Reads a control value, reflecting past either end (`p[-1] = 2·p[0] − p[1]`).
///
/// Reflection makes the spline pass exactly through the first and last values
/// with zero curvature there.
fn reflected(values: &[f64], i: isize) -> f64 {
    // Inside the row: read directly; outside, mirror through the end value.
    let last = values.len() as isize - 1;
    if (0..=last).contains(&i) {
        values[i as usize]
    } else if i < 0 {
        2.0 * values[0] - values[(-i) as usize]
    } else {
        2.0 * values[last as usize] - values[(2 * last - i) as usize]
    }
}

/// Evaluates the spline that starts at the first value and ends at the last,
/// at `u` from 0 (first value) to `values.len() − 1` (last value). Needs two or more values.
pub(super) fn evaluate(values: &[f64], u: f64) -> SplineValue {
    // Step 1: clamp u and find the segment and the local parameter t within it.
    let n = values.len();
    let top = (n - 1) as f64;
    let clamped = u.clamp(0.0, top);
    let segment = clamped.floor().min(top - 1.0).max(0.0);
    let t = clamped - segment;
    // Step 2: pick four control values around the segment, reflecting past the ends.
    let base = segment as isize;
    let (p0, p1, p2, p3) = (
        reflected(values, base - 1),
        reflected(values, base),
        reflected(values, base + 1),
        reflected(values, base + 2),
    );
    // Step 3: apply the uniform cubic B-spline basis and its derivatives.
    let (t2, t3) = (t * t, t * t * t);
    let v = ((1.0 - t).powi(3) * p0
        + (3.0 * t3 - 6.0 * t2 + 4.0) * p1
        + (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) * p2
        + t3 * p3)
        / 6.0;
    let d1 = (-((1.0 - t).powi(2)) * p0
        + (3.0 * t2 - 4.0 * t) * p1
        + (-3.0 * t2 + 2.0 * t + 1.0) * p2
        + t2 * p3)
        / 2.0;
    let d2 = (1.0 - t) * p0 + (3.0 * t - 2.0) * p1 + (-3.0 * t + 1.0) * p2 + t * p3;
    SplineValue { v, d1, d2 }
}

#[cfg(test)]
mod tests;
