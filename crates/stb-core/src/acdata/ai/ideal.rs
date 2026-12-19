//! `data/ideal_line.ai`: the version 3 line AC's hotlap challenge (Time Attack) and its
//! race engineer time the run against (T-193). Without it Time Attack crashes while it
//! sets up, on circuits and point-to-point tracks alike (Matt's AC logs, 17 Dec).
//!
//! Layout, decoded from Mugello's file and accepted by AC: a header of three `i32`
//! (version 3, point count, lap time in milliseconds), then 64 bytes per point: `x y z`,
//! four bytes AC ignores, speed (m/s), gas, brake, radius, the room to the left edge,
//! an unknown (0), camber, direction, the normal and the length to the next point
//! (0 on the last). The first and last records carry sentinel speed and radius. The
//! line starts on the timing line, as Mugello's does; on a point-to-point road it
//! runs from the start gate to the finish gate, which is what made Time Attack load.

use super::{AiError, AiPoint, DIRECTION};
use crate::math::{UP, Vec3};

/// File version AC reads for the ideal line.
pub const IDEAL_VERSION: i32 = 3;
/// Speed written at the line's first and last records, m/s (Mugello's sentinel).
const SENTINEL_SPEED: f32 = 277_777.5;
/// Radius written at the line's first and last records, metres (Mugello's sentinel).
const SENTINEL_RADIUS: f32 = 999_999.0;
/// Slowest speed counted when adding up the lap time, m/s, so a standing start does
/// not take forever.
const MIN_TIMED_SPEED: f64 = 1.0;
/// Milliseconds per second.
const MS_PER_S: f64 = 1000.0;
/// Fewest points an ideal line may have: a start and a finish.
const MIN_IDEAL_POINTS: usize = 2;

/// The index of the point of `points` nearest `at`.
fn nearest(points: &[AiPoint], at: Vec3) -> usize {
    // A straight scan: lines hold a few thousand points and this runs once per export.
    (0..points.len())
        .min_by(|&a, &b| {
            let (da, db) = (
                (points[a].position - at).length(),
                (points[b].position - at).length(),
            );
            da.total_cmp(&db)
        })
        .unwrap_or(0)
}

/// The index of the first point at or past `gate` along the line, searching from `from`
/// (the point nearest the gate): `from` itself, or the next point when the gate lies
/// ahead of `from`. AC's Time Attack crashed (`timeattack.cpp` line 174, 19 Dec) when the
/// first checkpoint sat ahead of the line's first point; the loading file has it behind.
fn at_or_past(points: &[AiPoint], from: usize, gate: Vec3) -> usize {
    // The last point has no next point to step to.
    let Some(next) = points.get(from + 1) else {
        return from;
    };
    // Step on when the gate is ahead of `from` along the direction of travel.
    let ahead = (gate - points[from].position).dot(next.position - points[from].position);
    if ahead > 0.0 { from + 1 } else { from }
}

/// The stretch of the racing line `points` the ideal line covers: from the first point at
/// or past `start` to the one nearest `finish` on an open road, or once round the lap from the
/// first point at or past `start` when `finish` is `None`.
///
/// # Errors
/// [`AiError::BadParams`] when the stretch would have fewer than two points.
pub fn ideal_stretch(
    points: &[AiPoint],
    start: Vec3,
    finish: Option<Vec3>,
) -> Result<Vec<AiPoint>, AiError> {
    // No points, no stretch (and nothing to index).
    if points.is_empty() {
        return Err(AiError::BadParams);
    }
    // The first checkpoint must not lie ahead of the line's first point.
    let from = at_or_past(points, nearest(points, start), start);
    let stretch: Vec<AiPoint> = match finish {
        // An open road: start gate to finish gate. The finish is looked for only past the
        // start, so a switchback passing near the finish earlier cannot cut the run short.
        Some(end) => points[from..=from + nearest(&points[from..], end)].to_vec(),
        // A lap: turned round to begin on the timing line.
        None => points[from..]
            .iter()
            .chain(&points[..from])
            .copied()
            .collect(),
    };
    if stretch.len() < MIN_IDEAL_POINTS {
        return Err(AiError::BadParams);
    }
    Ok(stretch)
}

/// The time to drive `points` at their speeds, milliseconds.
fn lap_time_ms(points: &[AiPoint]) -> i32 {
    // Each step at the speed of the point it starts from.
    let seconds: f64 = points
        .windows(2)
        .map(|w| {
            (w[1].position - w[0].position).length() / f64::from(w[0].speed).max(MIN_TIMED_SPEED)
        })
        .sum();
    (seconds * MS_PER_S).round() as i32
}

/// The 64-byte record of `p`, `length` metres from the next point, with the sentinels
/// when it `is_end`.
fn record(p: &AiPoint, length: f32, is_end: bool) -> [u8; 64] {
    let (speed, radius) = if is_end {
        (SENTINEL_SPEED, SENTINEL_RADIUS)
    } else {
        (p.speed, p.radius)
    };
    let [x, y, z] = p.position.to_f32();
    let [nx, ny, nz] = UP.to_f32();
    // Slot 3 is four bytes AC ignores; slot 9 is unknown and 0; slot 10 is the camber, 0.
    let floats = [
        x, y, z, 0.0, speed, p.gas, p.brake, radius, p.left, 0.0, 0.0, DIRECTION, nx, ny, nz,
        length,
    ];
    let mut out = [0_u8; 64];
    for (slot, v) in out.chunks_exact_mut(4).zip(floats) {
        slot.copy_from_slice(&v.to_le_bytes());
    }
    out
}

/// `data/ideal_line.ai` for `points`, in driving order (see [`ideal_stretch`]).
///
/// # Errors
/// [`AiError::BadParams`] for fewer than two points or more than the format counts.
pub fn write_ideal_line(points: &[AiPoint]) -> Result<Vec<u8>, AiError> {
    if points.len() < MIN_IDEAL_POINTS {
        return Err(AiError::BadParams);
    }
    let count = i32::try_from(points.len()).map_err(|_| AiError::BadParams)?;
    // Header: version, count, lap time.
    let mut out = Vec::with_capacity(12 + 64 * points.len());
    for word in [IDEAL_VERSION, count, lap_time_ms(points)] {
        out.extend(word.to_le_bytes());
    }
    // One record per point; the last has no next point.
    let last = points.len() - 1;
    for (i, p) in points.iter().enumerate() {
        let length = points
            .get(i + 1)
            .map_or(0.0, |n| (n.position - p.position).length() as f32);
        out.extend(record(p, length, i == 0 || i == last));
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
