//! The racing line of a point-to-point (A-to-B) track (T-071): an open line from the
//! road's start to its end. Cars start from a standstill on the grid and must stop
//! before the road runs out, so the line starts at rest and brakes to rest at the
//! end, and the finish gate goes where a car at full speed can still stop.

use super::open::{open_points, resampled};
use super::{AiError, AiParams, AiPoint, Ends, encode, fast_lane_points, write_fast_lane};
use crate::track::{Centreline, Frame};

/// Speed at the line's first and last points, m/s: a standing start, and stopped
/// before the road's end.
const AT_REST: f64 = 0.0;

/// The speed caps of a run `count` points long: at rest at both ends, free between.
fn run_caps(count: usize) -> Vec<f64> {
    let mut caps = vec![f64::INFINITY; count];
    for end in [0, count.saturating_sub(1)] {
        if let Some(cap) = caps.get_mut(end) {
            *cap = AT_REST;
        }
    }
    caps
}

/// The AI points of the run along the open `path` (frames from its start to its end,
/// distances rising from 0), resampled every `params.spacing_m`: from rest at the
/// start, braking to rest at the end. The road wear follows the same points.
///
/// # Errors
/// [`AiError::BadParams`] if any parameter is not a positive number, the path has
/// fewer than two frames or no length, or it would need too many points.
pub fn run_points(path: &[Frame], params: &AiParams) -> Result<Vec<AiPoint>, AiError> {
    let (frames, step) = resampled(path, params)?;
    Ok(open_points(&frames, step, params, &run_caps(frames.len())))
}

/// Writes `fast_lane.ai` for a point-to-point road along `path` (see [`run_points`]).
///
/// # Errors
/// As [`run_points`].
pub fn write_run(path: &[Frame], params: &AiParams) -> Result<Vec<u8>, AiError> {
    encode(&run_points(path, params)?, Ends::Open)
}

/// `ai/fast_lane.ai` for `line`: round the lap ([`write_fast_lane`]), or for an open
/// road from a standing start to a stop before its end ([`write_run`]).
///
/// # Errors
/// As [`write_fast_lane`] or [`write_run`].
pub fn write_racing_line(line: &Centreline, params: &AiParams) -> Result<Vec<u8>, AiError> {
    if line.is_open() {
        write_run(line.frames(), params)
    } else {
        write_fast_lane(line, params)
    }
}

/// The points `ai/fast_lane.ai` holds for `line`: round the lap, or the run of an open
/// road (see [`write_racing_line`]). The ideal line is cut from them.
///
/// # Errors
/// As [`fast_lane_points`] or [`run_points`].
pub fn racing_line_points(line: &Centreline, params: &AiParams) -> Result<Vec<AiPoint>, AiError> {
    if line.is_open() {
        run_points(line.frames(), params)
    } else {
        fast_lane_points(line, params)
    }
}

/// The road to keep past the finish gate of a run along `path`, metres: enough for
/// a car crossing the finish at the speed the line allows there (from a standing
/// start, with no braking for the end) to stop at `params.braking`, and at least
/// `min_m`. The whole road's length when nowhere along it leaves enough.
///
/// # Errors
/// As [`run_points`].
pub fn run_out_m(path: &[Frame], params: &AiParams, min_m: f64) -> Result<f64, AiError> {
    // Step 1: the speeds along the road with a standing start and nothing at the end.
    let (frames, step) = resampled(path, params)?;
    let mut caps = vec![f64::INFINITY; frames.len()];
    caps[0] = AT_REST;
    let points = open_points(&frames, step, params, &caps);
    // Step 2: the last point whose stopping distance fits in the road left after it.
    let length = frames.last().map_or(0.0, |f| f.distance);
    let room = |i: usize| length - frames[i].distance;
    let needed = |i: usize| {
        let speed = f64::from(points[i].speed);
        (speed * speed / (2.0 * params.braking)).max(min_m)
    };
    Ok((0..frames.len())
        .rev()
        .find(|&i| room(i) >= needed(i))
        .map_or(length, room))
}

#[cfg(test)]
mod tests;
