//! The path solver (LINE-2): the line through the placement points is the minimum-curvature
//! path that passes exactly through every point and stays inside the usable width. The
//! gentlest bend carries the most speed, so this is the most physical path between the
//! points the user sets. A port of the web app's `core/line/path-solver.ts`.

use super::looping::{keep_middle_lap, loop_pad, wrap_values};
use super::min_curvature::{CurvatureProblem, minimum_curvature};
use super::rows::LineRows;
use super::{RowIndex, problem_rows};
use crate::layout::{Layout, offset_point};

/// Rows each side averaged into a row's spacing, so its weight changes smoothly along the line.
const WEIGHT_WINDOW: usize = 4;
/// Smallest spacing a weight assumes, as a share of the centreline step, so a zero step cannot blow up.
const MIN_SPACING_SHARE: f64 = 0.05;
/// Fewest rows the solver works on.
const MIN_ROWS: usize = 5;

/// What the path solver needs of a placement point: where it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PathPoint {
    /// Centreline distance, metres.
    pub track_s: f64,
    /// Offset from the centreline, metres; positive is left.
    pub offset_m: f64,
}

/// Bend weights from the line's row spacing: 1 / spacing², relative to the centreline's spacing.
fn spacing_weights(p: &CurvatureProblem, offsets: &[f64]) -> Vec<f64> {
    // Step 1: the line's and the centreline's segment lengths between neighbouring rows.
    let n = offsets.len();
    let at = |j: usize| {
        (
            p.cx[j] + offsets[j] * p.nx[j],
            p.cy[j] + offsets[j] * p.ny[j],
        )
    };
    let seg: Vec<f64> = (0..n - 1)
        .map(|j| {
            let (a, b) = (at(j), at(j + 1));
            (b.0 - a.0).hypot(b.1 - a.1)
        })
        .collect();
    let step = (p.cx[1] - p.cx[0]).hypot(p.cy[1] - p.cy[0]);
    // Step 2: the mean spacing over a few rows each side, so the weights add no ripple of their own.
    // Step 3: weight each row by the inverse square of that spacing, guarding against a zero step.
    (0..n)
        .map(|j| {
            let (from, to) = (
                j.saturating_sub(WEIGHT_WINDOW),
                (j + WEIGHT_WINDOW - 1).min(n - 2),
            );
            let mean = seg[from..=to].iter().sum::<f64>() / (to - from + 1) as f64;
            (step / mean.max(MIN_SPACING_SHARE * step)).powi(2)
        })
        .collect()
}

/// Solves a circuit: the problem is extended past both ends with copies from the other end of
/// the lap, solved as an open line, and the middle lap kept, so the line meets itself (TRK-12).
fn solve_loop(base: &CurvatureProblem) -> Vec<f64> {
    // Step 1: extend every per-row vector; the ends of the extension keep their default offsets.
    let pad = loop_pad(base.cx.len());
    let wrap = |v: &[f64]| wrap_values(v, pad);
    let period = base.pins.len() - 1;
    let pins = (0..=period + 2 * pad)
        .map(|e| base.pins[super::looping::lap_row(e, pad, period)])
        .collect();
    let mut wide = CurvatureProblem {
        cx: wrap(&base.cx),
        cy: wrap(&base.cy),
        nx: wrap(&base.nx),
        ny: wrap(&base.ny),
        bound: wrap(&base.bound),
        start: wrap(&base.start),
        weight: Vec::new(),
        pins,
    };
    wide.weight = spacing_weights(&wide, &wide.start);
    // Step 2: solve the open problem, then keep the middle lap.
    let offsets = minimum_curvature(&wide);
    let mut lap = vec![0.0; base.cx.len()];
    keep_middle_lap(&offsets, pad, &mut lap);
    lap
}

/// Replaces `rows` with the minimum-curvature path through `points` (LINE-2).
///
/// The rows' current offsets are the starting guess, and `usable` is the usable half width at
/// every row. On an open track the two rows at each end keep their offsets; on a circuit the
/// line has no ends (TRK-12).
pub(super) fn solve_path(
    layout: &Layout,
    rows: &mut LineRows,
    usable: &[f64],
    points: &[PathPoint],
) {
    // Step 1: the solver needs five rows; shorter tracks keep their rows.
    let n = rows.track_s.len();
    if n < MIN_ROWS {
        return;
    }
    // Step 2: pin the row under every point on the track. Points past either end are not pinned,
    // even on a circuit: a corner across the start line is shaped by its points on the far side.
    let index = RowIndex::of(rows);
    let mut pins = vec![None; n];
    for p in points {
        if let Some(j) = index.on_track(p.track_s) {
            pins[if layout.closed && j == index.last {
                0
            } else {
                j
            }] = Some(p.offset_m);
        }
    }
    if layout.closed {
        pins[n - 1] = pins[0];
    }
    // Step 3: solve the least-bend offsets, each row's bend scaled by the line's own spacing so the
    // bend measured is true curvature. The default rows lie close to the answer, so they set the weights.
    let poses: Vec<_> = rows
        .track_s
        .iter()
        .map(|&s| layout.track_at(s).pose)
        .collect();
    let mut base = CurvatureProblem {
        bound: usable.to_vec(),
        start: rows.offset.clone(),
        pins,
        ..problem_rows(&poses)
    };
    let offsets = if layout.closed {
        solve_loop(&base)
    } else {
        base.weight = spacing_weights(&base, &rows.offset);
        minimum_curvature(&base)
    };
    // Step 4: write the solved offsets and positions back.
    for (j, (pose, offset)) in poses.iter().zip(offsets).enumerate() {
        let (x, y) = offset_point(pose, offset);
        (rows.x[j], rows.y[j], rows.offset[j]) = (x, y, offset);
    }
}

#[cfg(test)]
mod tests;
