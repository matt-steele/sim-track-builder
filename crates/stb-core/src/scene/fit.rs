//! Fits scene settings to a user's layout: moves the start line onto the
//! straightest stretch, and narrows the grass so tight turns do not fold it.

use super::build::{STRAIGHT_TOLERANCE_RAD, SceneError};
use super::markers::{MarkerLayout, marker_extent};
use crate::track::Centreline;

/// Candidate start lines are tried this far apart, metres.
const CANDIDATE_STEP_M: f64 = 2.0;
/// Share of the room inside the tightest turn the grass may use, so it never quite reaches the centre.
const GRASS_ROOM_SHARE: f64 = 0.9;
/// Narrowest grass band produced, metres.
pub const MIN_GRASS_M: f64 = 0.5;

/// The same loop with lap distance 0 moved to the sample at or after `distance`.
///
/// # Errors
/// Never in practice: the rebuilt loop has the same samples, re-based to start at 0.
pub fn starting_at(line: &Centreline, distance: f64) -> Result<Centreline, SceneError> {
    // Find the first sample at or past the new start, then rotate the list and re-base distances.
    let length = line.length();
    let at = distance.rem_euclid(length);
    let frames = line.frames();
    let first = frames.partition_point(|f| f.distance < at) % frames.len();
    let zero = frames[first].distance;
    let rotated = frames[first..]
        .iter()
        .chain(&frames[..first])
        .map(|f| {
            let mut f = *f;
            f.distance = (f.distance - zero).rem_euclid(length);
            f
        })
        .collect();
    Centreline::new(rotated, length).map_err(|_| SceneError::NotStraight)
}

/// The loop restarted where the grid and pit boxes find the straightest road.
///
/// # Errors
/// [`SceneError::NotStraight`] if no stretch of the lap is straight enough for them.
pub fn start_on_straight(
    line: &Centreline,
    layout: MarkerLayout,
) -> Result<Centreline, SceneError> {
    // Score every candidate by the most the heading changes over the markers' stretch.
    let (behind, ahead) = marker_extent(layout);
    let candidates = (line.length() / CANDIDATE_STEP_M).ceil() as usize;
    let (best, bend) = (0..candidates)
        .map(|i| i as f64 * CANDIDATE_STEP_M)
        .map(|d| (d, line.max_heading_change(d - behind, d + ahead)))
        .fold((0.0, f64::INFINITY), |a, b| if b.1 < a.1 { b } else { a });
    if bend > STRAIGHT_TOLERANCE_RAD {
        return Err(SceneError::NotStraight);
    }
    starting_at(line, best)
}

/// The widest grass band, up to `wanted_m`, that the tightest turn leaves room for.
#[must_use]
pub fn fit_grass_width(line: &Centreline, wanted_m: f64) -> f64 {
    let widest_half = line
        .frames()
        .iter()
        .map(|f| f.half_width_left.max(f.half_width_right))
        .fold(0.0, f64::max);
    let room = (line.min_turn_radius() - widest_half) * GRASS_ROOM_SHARE;
    wanted_m.min(room).max(MIN_GRASS_M)
}

#[cfg(test)]
mod tests;
