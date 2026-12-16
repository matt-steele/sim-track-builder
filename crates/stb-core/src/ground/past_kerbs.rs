//! Moving an area's outer boundary out past the kerbs beside it. The boundary is
//! first laid out from the bare road edge; then every sample moves outward, square to
//! the track, by the width of the kerb at its own place along the track. The seam
//! moves by the same amount at the same places, so the area keeps the shape it has
//! beside a bare road and never crosses a kerb, even where the kerb tapers between
//! two control points.

use super::outline::Edge;
use super::place::track_position;
use crate::layout::{PlanPoint, offset_point};

/// `samples` of a boundary laid out from the road edge, moved out past `edge`'s
/// kerbs. `at_knot` holds the sample index of each knot and `knot_s` each knot's
/// centreline distance (the first is the start anchor's; on a circuit the others may
/// be anywhere round the lap). Unchanged when there is no kerb on that side.
pub(super) fn shift_past_kerbs(
    edge: &Edge,
    mut samples: Vec<PlanPoint>,
    at_knot: &[usize],
    knot_s: &[f64],
) -> Vec<PlanPoint> {
    // Step 1: nothing to do without a kerb on this side (most areas, and old tracks).
    if !edge.kerbs.spans.iter().any(|k| k.side == edge.side) {
        return samples;
    }
    // Step 2: each knot's distance counted on from the start anchor, so they increase.
    let along = unwrapped(edge, knot_s);
    let final_knot = at_knot.len().saturating_sub(2);
    for (k, pair) in at_knot.windows(2).enumerate() {
        let (first, last) = (pair[0], pair[1]);
        // A knot shared by two stretches moves once: each stretch stops short of its
        // end knot, except the last.
        let end = if k == final_knot { last + 1 } else { last };
        for (i, sample) in samples.iter_mut().enumerate().take(end).skip(first) {
            // Step 3: guess the sample's place along the track between its knots, then
            // find it near there (so it stays on its own leg of a hairpin).
            let share = if last > first {
                (i - first) as f64 / (last - first) as f64
            } else {
                0.0
            };
            let guess = along[k] + (along[k + 1] - along[k]) * share;
            *sample = moved(edge, *sample, guess);
        }
    }
    samples
}

/// The knots' distances made to increase from the first: on a circuit each is moved
/// by whole laps to lie at or after the start anchor.
fn unwrapped(edge: &Edge, knot_s: &[f64]) -> Vec<f64> {
    let from = knot_s.first().copied().unwrap_or(0.0);
    if !edge.layout.closed {
        return knot_s.to_vec();
    }
    let lap = edge.layout.length_m;
    let mut out: Vec<f64> = knot_s
        .iter()
        .map(|&s| from + (s - from).rem_euclid(lap))
        .collect();
    // The end anchor was already counted on past the start (it may be a whole lap on).
    if let (Some(last), Some(&end)) = (out.last_mut(), knot_s.last()) {
        *last = end;
    }
    out
}

/// Sample `at`, whose place along the track is near `guess`, moved outward square to
/// the track by the width of the kerb at its place.
fn moved(edge: &Edge, at: PlanPoint, guess: f64) -> PlanPoint {
    let (s, offset) = track_position(edge.layout, at, Some(edge.lap(guess)));
    let kerb = edge.kerbs.width_at(edge.side, s);
    if kerb <= 0.0 {
        return at;
    }
    let pose = edge.layout.track_at(s).pose;
    offset_point(&pose, offset + edge.side.sign() * kerb)
}

#[cfg(test)]
mod tests;
