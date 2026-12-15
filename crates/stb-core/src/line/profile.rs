//! The width the line may use, and the lateral offset its control points ask for (LINE-1, LINE-2).
//! A port of the web app's `core/line/offset-profile.ts` and `core/line/usable-envelope.ts`.

use super::control_points::ControlPoint;
use crate::layout::{Layout, smootherstep};

/// Largest offset as a fraction of the local centreline radius. Offsetting further toward
/// the inside of a very tight bend would fold the line into a near-cusp.
const MAX_OFFSET_PER_RADIUS: f64 = 0.5;

/// Side (-1 right usable edge to +1 left usable edge) at centreline distance `s`.
///
/// Between control points the side eases with a quintic smootherstep, smooth through
/// every point; before the first and after the last it holds steady. 0 with no points.
pub(super) fn side_at(points: &[ControlPoint], s: f64) -> f64 {
    // Step 1: no corners means drive the centreline; outside the points, hold the end side.
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return 0.0;
    };
    if s <= first.track_s {
        return first.side;
    }
    if s >= last.track_s {
        return last.side;
    }
    // Step 2: find the pair either side of s and ease between them.
    let index = points
        .windows(2)
        .position(|w| w[1].track_s >= s)
        .unwrap_or(0);
    let (a, b) = (&points[index], &points[index + 1]);
    let span = b.track_s - a.track_s;
    let along = if span > 0.0 {
        (s - a.track_s) / span
    } else {
        1.0
    };
    a.side + (b.side - a.side) * smootherstep(along)
}

/// Usable half width at centreline distance `s`: the half width less the edge margin, never
/// negative, and in a very tight bend well short of the bend's centre.
pub(super) fn usable_half_width(layout: &Layout, s: f64, edge_margin_m: f64) -> f64 {
    // Step 1: shrink the half width by the margin, but never past the centreline.
    let sample = layout.track_at(s);
    let by_width = (sample.half_width - edge_margin_m).max(0.0);
    // Step 2: in a tight bend, stay short of the bend's centre so the line cannot fold into a cusp.
    let curvature = sample.curvature.abs();
    if curvature > 0.0 {
        by_width.min(MAX_OFFSET_PER_RADIUS / curvature)
    } else {
        by_width
    }
}

/// A smooth envelope of `usable` over a window of ±`radius` entries that never exceeds it.
///
/// A running minimum (which stays under the input) followed by a running mean of the same
/// window (which removes the minimum's corners). Each averaged entry lies within `radius`
/// of entry j, so its minimum already includes entry j: the result never exceeds the input.
pub(super) fn usable_envelope(usable: &[f64], radius: usize) -> Vec<f64> {
    running(&running(usable, radius, Window::Min), radius, Window::Mean)
}

/// What a running window computes.
#[derive(Clone, Copy)]
enum Window {
    /// The smallest value in the window.
    Min,
    /// The mean of the window.
    Mean,
}

/// A running minimum or mean over ±`radius` entries, the window clipped at the ends.
fn running(values: &[f64], radius: usize, kind: Window) -> Vec<f64> {
    // Rows are short, so a direct scan of each window is fine.
    let last = values.len().saturating_sub(1);
    (0..values.len())
        .map(|j| {
            let window = &values[j.saturating_sub(radius)..=(j + radius).min(last)];
            match kind {
                Window::Min => window.iter().copied().fold(f64::INFINITY, f64::min),
                Window::Mean => window.iter().sum::<f64>() / window.len() as f64,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
