//! Encoding AI points as a version 7 `.ai` file, closed (`fast_lane.ai`) or open
//! (`pit_lane.ai`).

use super::{AiError, AiPoint, DETAIL_FLOATS, DIRECTION, HEADER_BYTES, POINT_BYTES, VERSION};
use crate::math::UP;

/// Bytes per detail record.
const DETAIL_BYTES: usize = DETAIL_FLOATS * 4;

/// Whether a line's last point joins back to its first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ends {
    /// A loop: the last point leads to the first (the racing line).
    Closed,
    /// A path with two ends (the pit lane).
    Open,
}

impl Ends {
    /// The index after `i` among `count` points: wrapping on a loop, held at the end otherwise.
    #[must_use]
    pub fn next(self, i: usize, count: usize) -> usize {
        match self {
            Self::Closed => (i + 1) % count,
            Self::Open => (i + 1).min(count - 1),
        }
    }
}

/// The file for `points`: header, point records, then detail records.
///
/// # Errors
/// [`AiError::BadParams`] if there are more points than the format counts.
pub fn encode(points: &[AiPoint], ends: Ends) -> Result<Vec<u8>, AiError> {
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
        let next = points[ends.next(index, points.len())];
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

#[cfg(test)]
mod tests;
