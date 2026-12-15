//! Rows and sampling for a closed circuit (TRK-12).
//!
//! The line on a circuit has no ends: it must meet itself smoothly at the start and
//! finish. Rather than a separate periodic solver, the rows are extended past both
//! ends with copies from the other end of the lap, solved and sampled as an open
//! line, and the middle lap is kept. A port of the web app's `core/line/loop-rows.ts`
//! and `core/line/loop-sampler.ts`.

use super::contract::LinePoint;
use super::rows::{LineRows, SUBSTEPS, parameter_at};

/// Longest extension past each end for solving, in rows (metres at the 1 m row step).
pub(super) const LOOP_PAD_ROWS: usize = 150;
/// Rows added each side for sampling: enough for the cubic spline to see past the seam.
const SAMPLE_PAD_ROWS: usize = 4;

/// The lap row (0 to `period − 1`) that extended row `e` stands for, with `pad` rows added before the lap.
pub(super) fn lap_row(e: usize, pad: usize, period: usize) -> usize {
    // Shift back by the pad, then wrap into one lap.
    (e as isize - pad as isize).rem_euclid(period as isize) as usize
}

/// How many rows to add each side for solving: at most [`LOOP_PAD_ROWS`], never more than a lap.
pub(super) fn loop_pad(row_count: usize) -> usize {
    // A short lap is copied whole on each side.
    LOOP_PAD_ROWS.min(row_count - 1)
}

/// Per-row values (the last repeating the first) extended with wrapped copies, `pad` rows each side.
pub(super) fn wrap_values(values: &[f64], pad: usize) -> Vec<f64> {
    // Every extended row reads its lap row.
    let period = values.len() - 1;
    (0..=period + 2 * pad)
        .map(|e| values[lap_row(e, pad, period)])
        .collect()
}

/// The lap's rows extended past both ends, with distances running on below 0 and past the lap.
fn extend_rows(rows: &LineRows, pad: usize) -> LineRows {
    // Positions and offsets repeat; distances count on, a lap less before the start and a lap more after.
    let period = rows.track_s.len() - 1;
    let lap = rows.track_s[period];
    let track_s = (0..=period + 2 * pad)
        .map(|e| {
            let laps = (e as isize - pad as isize).div_euclid(period as isize) as f64;
            rows.track_s[lap_row(e, pad, period)] + laps * lap
        })
        .collect();
    LineRows {
        x: wrap_values(&rows.x, pad),
        y: wrap_values(&rows.y, pad),
        track_s,
        offset: wrap_values(&rows.offset, pad),
    }
}

/// Copies the middle lap of `extended` back into `target`, the last row repeating the first exactly.
///
/// The open solve's copy of the lap's start and its copy a lap on need not agree, above
/// all on a long straight, which would leave a step at the start line. So the lap's first
/// `pad` rows fade from the copy a lap on into the middle copy: both pass every pinned
/// point and stay on the track, and so does a blend of them.
pub(super) fn keep_middle_lap(extended: &[f64], pad: usize, target: &mut [f64]) {
    // Row j of the lap is extended row j + pad, faded in from row j + pad + period over the first pad rows.
    let period = target.len() - 1;
    for j in 0..period {
        let middle = extended[j + pad];
        let late = if j < pad {
            1.0 - j as f64 / pad as f64
        } else {
            0.0
        };
        target[j] = if late > 0.0 {
            (1.0 - late) * middle + late * extended[j + pad + period]
        } else {
            middle
        };
    }
    target[period] = target[0];
}

/// Samples a circuit's solved rows (the last repeating the first) evenly by the line's
/// own length, about `target_step_m` apart. Returns points round to the start again and the lap length.
pub(super) fn sample_loop(rows: &LineRows, target_step_m: f64) -> (Vec<LinePoint>, f64) {
    // Step 1: extend the rows and measure the lap between the start row and the same row a lap on.
    let period = rows.track_s.len() - 1;
    let pad = SAMPLE_PAD_ROWS.min(period);
    let wide = extend_rows(rows, pad);
    let lengths = wide.arc_lengths();
    let from = lengths[pad * SUBSTEPS];
    let length_m = lengths[(pad + period) * SUBSTEPS] - from;
    let count = ((length_m / target_step_m).ceil() as usize).max(1);
    // Step 2: place a point at every whole step of the lap, measured from the start line.
    let mut points: Vec<LinePoint> = Vec::with_capacity(count + 1);
    let mut hint = pad * SUBSTEPS;
    for i in 0..=count {
        let s = length_m * i as f64 / count as f64;
        let (u, index) = parameter_at(&lengths, from + s, hint);
        hint = index;
        points.push(wide.point_at(u, s, points.last().map(|p| p.heading)));
    }
    // Step 3: the closing point is the opening one a lap on: same place and curvature, distance and heading counted on.
    let (first, heading) = (points[0], points[count].heading);
    points[count] = LinePoint {
        s: length_m,
        track_s: rows.track_s[period],
        heading,
        ..first
    };
    (points, length_m)
}

#[cfg(test)]
mod tests;
