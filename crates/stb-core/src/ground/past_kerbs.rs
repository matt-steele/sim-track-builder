//! Moving an area's outer boundary out past the kerbs beside it. The boundary is
//! first laid out from the bare road edge; then every sample moves outward, square to
//! the track, by the width of the kerb at its own place along the track. The seam
//! moves by the same amount at the same places, so the area keeps the shape it has
//! beside a bare road and never crosses a kerb, even where the kerb tapers between
//! two control points.

use super::outline::Edge;
use super::place::track_position;
use crate::layout::{PlanPoint, offset_point};

/// How far from the bare road edge a kerb's hold on an area's boundary has fully faded,
/// metres. Beside the road the boundary clears the kerb; further out a kerb's taper
/// would only put a step in the curve, so the shift dies away (smoothly) by here.
pub(super) const KERB_FADE_M: f64 = 6.0;

/// Iterations of the search in [`out_from_distance`]; the interval halves each time.
const SEARCH_STEPS: usize = 40;

/// The share of a kerb's width that still moves a boundary point `out_m` out from the
/// bare road edge: 1 at the edge, 0 from [`KERB_FADE_M`] on, easing between.
pub(super) fn kerb_share(out_m: f64) -> f64 {
    let t = (out_m / KERB_FADE_M).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// The distance from the bare road edge of a point `out_m` out past a kerb `kerb_m`
/// wide: the full width beside the road, none far out.
pub(super) fn distance_from_edge(kerb_m: f64, out_m: f64) -> f64 {
    out_m + kerb_m * kerb_share(out_m)
}

/// The inverse of [`distance_from_edge`]: how far out past a kerb `kerb_m` wide lies a
/// point `distance_m` from the bare edge.
pub(super) fn out_from_distance(kerb_m: f64, distance_m: f64) -> f64 {
    // Step 1: bisect, as the distance grows with the offset.
    let (mut low, mut high) = (0.0, distance_m.max(0.0));
    for _ in 0..SEARCH_STEPS {
        let mid = 0.5 * (low + high);
        if distance_from_edge(kerb_m, mid) < distance_m {
            low = mid;
        } else {
            high = mid;
        }
    }
    0.5 * (low + high)
}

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
    // The kerb's width counts in full beside the road and fades out beyond it, so a
    // kerb's taper puts no step in a boundary that is well clear of the road.
    let out = edge.side.sign() * offset - edge.layout.track_at(s).half_width;
    let kerb = edge.kerbs.width_at(edge.side, s) * kerb_share(out);
    if kerb <= 0.0 {
        return at;
    }
    // Move the sample by the kerb along the track's outward direction there, rather than
    // placing it afresh from its projected offset (which would carry the projection's
    // noise into the curve).
    let pose = edge.layout.track_at(s).pose;
    let (from, to) = (
        offset_point(&pose, 0.0),
        offset_point(&pose, edge.side.sign() * kerb),
    );
    (at.0 + to.0 - from.0, at.1 + to.1 - from.1)
}

#[cfg(test)]
mod tests;
