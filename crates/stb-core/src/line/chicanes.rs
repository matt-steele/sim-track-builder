//! Gives every chicane the line with the least bend through it (LINE-1, LINE-4, TRK-5).
//!
//! Easing the offset from one side to the other, as the widest arc does for single corners,
//! makes a chicane jink: the centreline already bends through it, so the eased offset adds a
//! bend of its own. A driver instead takes the straightest path the track allows, so through
//! each chicane the line is the minimum-curvature path between the control points either side.
//! A port of the web app's `core/line/chicane-spans.ts`.

use super::contract::HandleKind;
use super::control_points::ControlPoint;
use super::min_curvature::{CurvatureProblem, minimum_curvature};
use super::rows::LineRows;
use super::{RowIndex, problem_rows};
use crate::layout::{Layout, offset_point};

/// Fewest rows worth optimising: two held at each end and at least one free.
const MIN_ROWS: usize = 5;

/// A stretch of rows, inclusive at both ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RowSpan {
    /// First row.
    from: usize,
    /// Last row.
    to: usize,
}

/// The rows from the control point before each chicane's first apex to the one after its last apex.
fn chicane_spans(layout: &Layout, points: &[ControlPoint], rows: &RowIndex) -> Vec<RowSpan> {
    let mut spans = Vec::new();
    for (c, pair) in layout.corners.windows(2).enumerate() {
        // Step 1: a chicane is two corners of the same element.
        if pair[0].element != pair[1].element {
            continue;
        }
        // Step 2: its span runs from the point before its first apex to the point after its last apex.
        let is_apex =
            |p: &ControlPoint, corner| p.kind == HandleKind::Apex && p.corner_index == corner;
        let first = points.iter().position(|p| is_apex(p, c));
        let last_apex = points.iter().rposition(|p| is_apex(p, c + 1));
        let (Some(first), Some(last_apex)) = (first, last_apex) else {
            continue;
        };
        let from = first
            .checked_sub(1)
            .map_or(0, |i| rows.nearest(points[i].track_s));
        let to = points
            .get(last_apex + 1)
            .map_or(rows.last, |p| rows.nearest(p.track_s));
        if to + 1 >= from + MIN_ROWS {
            spans.push(RowSpan { from, to });
        }
    }
    spans
}

/// Replaces one span's rows with the minimum-curvature line, keeping its two end rows on each side.
fn smooth_span(layout: &Layout, rows: &mut LineRows, span: RowSpan, usable: &[f64]) {
    // Step 1: gather the centreline, normals, bounds and current offsets for the span.
    let range = span.from..=span.to;
    let poses: Vec<_> = rows.track_s[range.clone()]
        .iter()
        .map(|&s| layout.track_at(s).pose)
        .collect();
    let problem = CurvatureProblem {
        bound: usable[range.clone()].to_vec(),
        start: rows.offset[range].to_vec(),
        ..problem_rows(&poses)
    };
    let offsets = minimum_curvature(&problem);
    // Step 2: write the new offsets and positions back.
    for (k, (pose, offset)) in poses.iter().zip(offsets).enumerate() {
        let (x, y) = offset_point(pose, offset);
        let j = span.from + k;
        (rows.x[j], rows.y[j], rows.offset[j]) = (x, y, offset);
    }
}

/// Runs the least-bend line through every chicane, changing `rows` in place.
pub(super) fn smooth_chicanes(
    layout: &Layout,
    rows: &mut LineRows,
    points: &[ControlPoint],
    usable: &[f64],
) {
    // Rows are evenly spaced along the centreline, so a distance maps straight to an index.
    let index = RowIndex::of(rows);
    for span in chicane_spans(layout, points, &index) {
        smooth_span(layout, rows, span, usable);
    }
}

#[cfg(test)]
mod tests;
