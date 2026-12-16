//! Which of a raised pit lane's frames are a bridge deck over the track (T-086), by
//! the same rule the main road's own overpasses use (T-129): raised at least
//! [`OVERPASS_CLEARANCE_M`] and near enough the road under it that the land must pass
//! under the lane to follow the road. Further out a raised lane is an embankment the
//! land meets at its edges.

use super::Ground;
use crate::pit::shape::PitShape;
use crate::terrain::{MAX_SPAN_REACH_M, OVERPASS_CLEARANCE_M, SPAN_SHOULDER_M, SPAN_SLOPE};

/// How far `raises` (one per sample of `shape`) lift the lane at distance `s` along
/// it, metres, between the samples either side.
pub(super) fn raise_at(shape: &PitShape, raises: &[f64], s: f64) -> f64 {
    // Find the pair of samples round `s`, as `PitShape::sample_at` does.
    let count = shape.samples.len().min(raises.len());
    if count < 2 {
        return raises.first().copied().unwrap_or(0.0);
    }
    let upper = shape.samples[..count]
        .partition_point(|p| p.s < s)
        .clamp(1, count - 1);
    let (a, b) = (&shape.samples[upper - 1], &shape.samples[upper]);
    let span = b.s - a.s;
    let t = if span > 0.0 {
        ((s - a.s) / span).clamp(0.0, 1.0)
    } else {
        0.0
    };
    raises[upper - 1] + (raises[upper] - raises[upper - 1]) * t
}

/// Per sample of `shape`, raised by `raises` above the `ground`, whether it is on a
/// bridge deck; empty when none is.
pub(super) fn decks(shape: &PitShape, raises: &[f64], ground: Ground) -> Vec<bool> {
    let decks: Vec<bool> = shape
        .samples
        .iter()
        .zip(raises)
        .map(|(p, &raise)| {
            // Step 1: high enough over the ground to be another level.
            if raise < OVERPASS_CLEARANCE_M {
                return false;
            }
            // Step 2: and its near edge within the fall from the deck to the road's shoulder.
            let fall = (SPAN_SHOULDER_M + raise / SPAN_SLOPE).min(MAX_SPAN_REACH_M);
            let near_edge = ground.off_road_m(p.pose.x, p.pose.y) - p.half_width;
            near_edge <= fall
        })
        .collect();
    if decks.contains(&true) {
        decks
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests;
