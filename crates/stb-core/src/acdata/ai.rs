//! `ai/fast_lane.ai`: the line AI cars follow, version 7.
//!
//! Layout, from the Mugello reference: a header of four `i32` (version, point
//! count, lap time, sample count); then per point `x y z` (`f32`), the distance
//! along the line (`f32`) and the point index (`i32`); then an `i32` count and
//! 18 `f32` per point. Mugello's file carries a further 1.2 MB block that is not
//! decoded yet; the reader ignores trailing bytes and the writer omits them.

mod profile;

use std::fmt;

use crate::math::{UP, Vec3};
use crate::track::Centreline;
use profile::speed_profile;

/// File version written and read.
pub const VERSION: i32 = 7;
/// Bytes of the header: four `i32`.
const HEADER_BYTES: usize = 16;
/// Bytes per point record: three positions, a distance and an index.
const POINT_BYTES: usize = 20;
/// `f32` values per detail record.
const DETAIL_FLOATS: usize = 18;
/// Bytes per detail record.
const DETAIL_BYTES: usize = DETAIL_FLOATS * 4;
/// The value AC writes in the `direction` slot of every Mugello record.
const DIRECTION: f32 = -1.0;
/// Radius reported on straights, metres, as a stand-in for infinity.
pub const STRAIGHT_RADIUS_M: f64 = 10_000.0;
/// Standard gravity, m/s², for lateral acceleration in g.
pub(super) const GRAVITY: f64 = 9.81;
/// Default distance between AI points, metres.
pub const DEFAULT_SPACING_M: f64 = 2.0;
/// Default cornering grip the line assumes, in g.
pub const DEFAULT_LATERAL_G: f64 = 1.1;
/// Default top speed asked for, m/s.
pub const DEFAULT_MAX_SPEED: f64 = 80.0;
/// Default braking the line assumes, m/s².
pub const DEFAULT_BRAKING: f64 = 9.0;
/// Default acceleration the line assumes, m/s².
pub const DEFAULT_ACCELERATION: f64 = 5.0;
/// Fewest points a line may have.
const MIN_POINTS: usize = 3;
/// Heading change below which a step counts as straight, radians.
const STRAIGHT_TURN_RAD: f64 = 1e-9;
/// Most points an AI line may have, which bounds memory use (a 2 km lap at 1 cm).
pub const MAX_POINTS: usize = 200_000;

/// How the AI line is sampled and how fast it asks cars to go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AiParams {
    /// Distance between points, metres. Mugello's is about 1.6.
    pub spacing_m: f64,
    /// Cornering grip the line assumes, in g.
    pub lateral_g: f64,
    /// Top speed asked for, m/s.
    pub max_speed: f64,
    /// Braking the line assumes, m/s².
    pub braking: f64,
    /// Acceleration the line assumes, m/s².
    pub acceleration: f64,
}

impl Default for AiParams {
    /// The `DEFAULT_*` values below.
    fn default() -> Self {
        Self {
            spacing_m: DEFAULT_SPACING_M,
            lateral_g: DEFAULT_LATERAL_G,
            max_speed: DEFAULT_MAX_SPEED,
            braking: DEFAULT_BRAKING,
            acceleration: DEFAULT_ACCELERATION,
        }
    }
}

/// Why an AI line could not be written or read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiError {
    /// A parameter is zero, negative or not finite.
    BadParams,
    /// The file is too short, has the wrong version, or counts that disagree.
    BadFile,
}

impl fmt::Display for AiError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::BadParams => write!(f, "AI line parameters must be positive numbers"),
            Self::BadFile => write!(f, "not a version 7 fast_lane.ai file"),
        }
    }
}

impl std::error::Error for AiError {}

/// One point of the AI line, the parts this crate writes and reads back.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AiPoint {
    /// Position, metres.
    pub position: Vec3,
    /// Distance along the line from the first point, metres.
    pub distance: f32,
    /// Target speed, m/s.
    pub speed: f32,
    /// Throttle, 0 to 1.
    pub gas: f32,
    /// Brake, 0 to 1.
    pub brake: f32,
    /// Lateral acceleration in g; positive turns towards the frame's side.
    pub lateral_g: f32,
    /// Corner radius, metres (large on straights).
    pub radius: f32,
    /// Room to the track edge on the side of the frame's side vector, metres.
    pub left: f32,
    /// Room to the track edge on the other side, metres.
    pub right: f32,
    /// Direction of travel (unit vector).
    pub forward: Vec3,
}

/// Number of AI points for `line` at the requested spacing (at least 3).
fn point_count(line: &Centreline, params: &AiParams) -> usize {
    (line.length() / params.spacing_m)
        .ceil()
        .max(MIN_POINTS as f64) as usize
}

/// Samples `line` into AI points: positions, widths, headings and a speed profile.
fn sample_points(line: &Centreline, params: &AiParams) -> Vec<AiPoint> {
    let count = point_count(line, params);
    let step = line.length() / count as f64;
    let frames: Vec<_> = (0..count)
        .map(|i| line.sample_at(i as f64 * step))
        .collect();
    // Radius from the heading change over one step, and the speed the grip allows there.
    let radii: Vec<f64> = (0..count)
        .map(|i| {
            // Turns are measured on the map, so crests and dips don't slow the AI like corners.
            let (a, b) = (frames[i].heading(), frames[(i + 1) % count].heading());
            let turn = a.dot(b).clamp(-1.0, 1.0).acos();
            if turn < STRAIGHT_TURN_RAD {
                STRAIGHT_RADIUS_M
            } else {
                (step / turn).min(STRAIGHT_RADIUS_M)
            }
        })
        .collect();
    let speeds = speed_profile(&radii, step, params);
    (0..count)
        .map(|i| {
            let f = &frames[i];
            let next_speed = speeds[(i + 1) % count];
            let accel = (next_speed * next_speed - speeds[i] * speeds[i]) / (2.0 * step);
            let side_sign = f
                .side
                .dot(frames[(i + 1) % count].forward - f.forward)
                .signum();
            AiPoint {
                position: f.position,
                distance: (i as f64 * step) as f32,
                speed: speeds[i] as f32,
                gas: (accel / params.acceleration).clamp(0.0, 1.0) as f32,
                brake: (-accel / params.braking).clamp(0.0, 1.0) as f32,
                lateral_g: lateral_g(side_sign, speeds[i], radii[i]),
                radius: radii[i] as f32,
                left: f.half_width_left as f32,
                right: f.half_width_right as f32,
                forward: f.forward,
            }
        })
        .collect()
}

/// Lateral acceleration in g: `speed² / radius`, signed by turn direction, and 0 on straights.
fn lateral_g(side_sign: f64, speed: f64, radius: f64) -> f32 {
    // Straights carry the stand-in radius, which would give a phantom cornering force.
    if radius >= STRAIGHT_RADIUS_M {
        return 0.0;
    }
    (side_sign * speed * speed / radius / GRAVITY) as f32
}

/// Checks the parameters are positive finite numbers.
fn check(params: &AiParams) -> Result<(), AiError> {
    let all = [
        params.spacing_m,
        params.lateral_g,
        params.max_speed,
        params.braking,
        params.acceleration,
    ];
    if all.iter().all(|v| v.is_finite() && *v > 0.0) {
        Ok(())
    } else {
        Err(AiError::BadParams)
    }
}

/// Writes `fast_lane.ai` for a flat closed centreline, using the centreline as the racing line.
///
/// # Errors
/// [`AiError::BadParams`] if any parameter is not a positive number.
pub fn write_fast_lane(line: &Centreline, params: &AiParams) -> Result<Vec<u8>, AiError> {
    check(params)?;
    // Refuse spacings that would need an unreasonable number of points.
    if point_count(line, params) > MAX_POINTS {
        return Err(AiError::BadParams);
    }
    let points = sample_points(line, params);
    let count = i32::try_from(points.len()).map_err(|_| AiError::BadParams)?;
    let mut out =
        Vec::with_capacity(HEADER_BYTES + points.len() * (POINT_BYTES + DETAIL_BYTES) + 4);
    // Header: version, point count, lap time (unknown, 0), sample count (0).
    for word in [VERSION, count, 0, 0] {
        out.extend(word.to_le_bytes());
    }
    // Points: position, distance, index.
    for (index, p) in points.iter().enumerate() {
        for v in p.position.to_f32() {
            out.extend(v.to_le_bytes());
        }
        out.extend(p.distance.to_le_bytes());
        out.extend((index as i32).to_le_bytes());
    }
    // Details: a count, then 18 floats per point.
    out.extend(count.to_le_bytes());
    for (index, p) in points.iter().enumerate() {
        let next = points[(index + 1) % points.len()];
        let length = (next.position - p.position).length() as f32;
        let up = UP.to_f32();
        let [fx, fy, fz] = p.forward.to_f32();
        // Slots 16 and 17 are the tag (0) and the grade, the road's slope, which equals forward.y
        // (checked against Mugello's records).
        let record: [f32; DETAIL_FLOATS] = [
            p.speed,
            p.gas,
            p.brake,
            p.lateral_g,
            p.radius,
            p.left,
            p.right,
            0.0,
            DIRECTION,
            up[0],
            up[1],
            up[2],
            length,
            fx,
            fy,
            fz,
            0.0,
            fy,
        ];
        for v in record {
            out.extend(v.to_le_bytes());
        }
    }
    Ok(out)
}

/// Reads a `i32` at `offset`.
fn int_at(bytes: &[u8], offset: usize) -> Option<i32> {
    Some(i32::from_le_bytes(
        bytes.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

/// Reads an `f32` at `offset`.
fn float_at(bytes: &[u8], offset: usize) -> Option<f32> {
    Some(f32::from_le_bytes(
        bytes.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

/// Reads the points of a version 7 `fast_lane.ai`, ignoring any bytes after the details.
///
/// # Errors
/// [`AiError::BadFile`] for a short file, another version, or disagreeing counts.
pub fn read_fast_lane(bytes: &[u8]) -> Result<Vec<AiPoint>, AiError> {
    let bad = || AiError::BadFile;
    // Header and point count, checked against the file size before reading further.
    if int_at(bytes, 0) != Some(VERSION) {
        return Err(bad());
    }
    let count = usize::try_from(int_at(bytes, 4).ok_or_else(bad)?).map_err(|_| bad())?;
    // Sizes are checked so a huge count cannot overflow on 32-bit targets.
    let details = count
        .checked_mul(POINT_BYTES)
        .and_then(|n| n.checked_add(HEADER_BYTES))
        .ok_or_else(bad)?;
    let end = count
        .checked_mul(DETAIL_BYTES)
        .and_then(|n| n.checked_add(details + 4))
        .ok_or_else(bad)?;
    if bytes.len() < end || int_at(bytes, details) != i32::try_from(count).ok() {
        return Err(bad());
    }
    (0..count)
        .map(|i| {
            let p = HEADER_BYTES + i * POINT_BYTES;
            let d = details + 4 + i * DETAIL_BYTES;
            let f = |base: usize, k: usize| float_at(bytes, base + 4 * k).ok_or_else(bad);
            Ok(AiPoint {
                position: Vec3::new(
                    f64::from(f(p, 0)?),
                    f64::from(f(p, 1)?),
                    f64::from(f(p, 2)?),
                ),
                distance: f(p, 3)?,
                speed: f(d, 0)?,
                gas: f(d, 1)?,
                brake: f(d, 2)?,
                lateral_g: f(d, 3)?,
                radius: f(d, 4)?,
                left: f(d, 5)?,
                right: f(d, 6)?,
                forward: Vec3::new(
                    f64::from(f(d, 13)?),
                    f64::from(f(d, 14)?),
                    f64::from(f(d, 15)?),
                ),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
