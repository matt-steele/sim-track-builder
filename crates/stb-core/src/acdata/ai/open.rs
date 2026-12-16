//! `ai/pit_lane.ai`: the open line AI cars follow through the pits, from where it
//! leaves the racing line to where it rejoins it, held to the pit speed limit.

use super::profile::open_speed_profile;
use super::{
    AiError, AiParams, AiPoint, Ends, MAX_POINTS, check, encode, point_count, points_from, radii,
};
use crate::track::Frame;

/// Fewest frames a path needs to have a length and a direction.
const MIN_PATH_FRAMES: usize = 2;

/// A stretch of the line held to a speed: the pit limiter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedLimit {
    /// Distance along the line where the limit starts, metres.
    pub from_m: f64,
    /// Distance along the line where it ends, metres.
    pub to_m: f64,
    /// The limit, m/s.
    pub speed: f64,
}

/// The frame `distance` metres along `path` (frames in order with rising distances),
/// read between the two frames either side: position and widths blend, and the
/// heading is the segment's own.
fn frame_at(path: &[Frame], distance: f64) -> Frame {
    let after = path
        .iter()
        .position(|f| f.distance > distance)
        .unwrap_or(path.len() - 1)
        .max(1);
    let (a, b) = (&path[after - 1], &path[after]);
    let span = b.distance - a.distance;
    let t = if span > 0.0 {
        ((distance - a.distance) / span).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let blend = |x: f64, y: f64| x + (y - x) * t;
    Frame::flat(
        a.position + (b.position - a.position) * t,
        b.position - a.position,
        distance,
        blend(a.half_width_left, b.half_width_left),
        blend(a.half_width_right, b.half_width_right),
    )
}

/// `path` (frames in order with distances rising from 0) resampled every
/// `params.spacing_m`, with a point at each end, and the step between the points.
///
/// # Errors
/// [`AiError::BadParams`] if any parameter is not a positive number, the path has
/// fewer than two frames or no length, or it would need too many points.
pub(super) fn resampled(path: &[Frame], params: &AiParams) -> Result<(Vec<Frame>, f64), AiError> {
    check(params)?;
    let length = path.last().map_or(0.0, |f| f.distance);
    if path.len() < MIN_PATH_FRAMES || !(length.is_finite() && length > 0.0) {
        return Err(AiError::BadParams);
    }
    // An open line has a point at each end, so `count` steps make `count + 1` points.
    let count = point_count(length, params);
    if count >= MAX_POINTS {
        return Err(AiError::BadParams);
    }
    let step = length / count as f64;
    let frames = (0..=count)
        .map(|i| frame_at(path, i as f64 * step))
        .collect();
    Ok((frames, step))
}

/// The AI points of an open line through the resampled `frames`, `step` apart, with
/// each point's speed held to its entry in `caps` (m/s; infinity for no limit).
pub(super) fn open_points(
    frames: &[Frame],
    step: f64,
    params: &AiParams,
    caps: &[f64],
) -> Vec<AiPoint> {
    let radii = radii(frames, step, Ends::Open);
    let speeds = open_speed_profile(&radii, step, params, caps);
    points_from(frames, &radii, &speeds, step, params, Ends::Open)
}

/// Writes `pit_lane.ai` for the open `path` (frames from its start to its end, with
/// distances rising from 0), resampled every `params.spacing_m`, with speeds held
/// to `limit` along its stretch.
///
/// # Errors
/// [`AiError::BadParams`] if any parameter is not a positive number, the path has
/// fewer than two frames or no length, or it would need too many points.
pub fn write_pit_lane(
    path: &[Frame],
    params: &AiParams,
    limit: Option<SpeedLimit>,
) -> Result<Vec<u8>, AiError> {
    let (frames, step) = resampled(path, params)?;
    // The limiter caps the speed along its stretch only.
    let caps: Vec<f64> = frames
        .iter()
        .map(|f| match limit {
            Some(l) if (l.from_m..=l.to_m).contains(&f.distance) => l.speed,
            _ => f64::INFINITY,
        })
        .collect();
    encode(&open_points(&frames, step, params, &caps), Ends::Open)
}

#[cfg(test)]
mod tests;
