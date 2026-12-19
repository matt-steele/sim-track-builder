//! The saved description of edge trims and the checks on them.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::layout::{Layout, Station, station_s};
use crate::pit::Side;

/// Most a trim point may move an edge, metres. Trims are meant to be subtle.
pub const MAX_TRIM_M: f64 = 3.0;
/// How far a run of points' effect fades out beyond its ends, metres.
pub const FADE_M: f64 = 30.0;
/// Closest two points on one edge may be along the road, metres.
pub const MIN_TRIM_GAP_M: f64 = 2.0;
/// Most trim points a track may have, both edges together.
pub const MAX_EDGE_TRIMS: usize = 128;

/// One trim point: at `station`, the `side` edge is moved by `trim_m`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeTrim {
    /// Which edge.
    pub side: Side,
    /// Where along the track, anchored to an element like a wall's ends.
    pub station: Station,
    /// Metres the edge moves out (positive) or in (negative) there.
    pub trim_m: f64,
}

impl EdgeTrim {
    /// A trim of `trim_m` on `side` at `station`.
    #[must_use]
    pub fn new(side: Side, station: Station, trim_m: f64) -> Self {
        Self {
            side,
            station,
            trim_m,
        }
    }

    /// The same trim seen driving the other way: the edges swap and the station is
    /// measured from the other end of its element, so it stays where it is on the ground.
    #[must_use]
    pub fn reversed(&self) -> Self {
        Self {
            side: self.side.opposite(),
            station: Station::new(&self.station.element, 1.0 - self.station.fraction),
            trim_m: self.trim_m,
        }
    }
}

/// Why a set of trims is refused.
#[derive(Debug, Clone, PartialEq)]
pub enum TrimError {
    /// A trim larger than [`MAX_TRIM_M`] either way, or not a number.
    BadTrim(f64),
    /// A station fraction outside 0 to 1.
    BadFraction(f64),
    /// A station on an element the track lacks.
    NoSuchElement(String),
    /// Two points on one edge closer than [`MIN_TRIM_GAP_M`].
    TooClose,
    /// More than [`MAX_EDGE_TRIMS`] points.
    TooMany,
}

impl fmt::Display for TrimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadTrim(t) => write!(f, "an edge trim must be within {MAX_TRIM_M} m, not {t}"),
            Self::BadFraction(t) => write!(f, "a trim point must be on an element, not at {t}"),
            Self::NoSuchElement(id) => write!(f, "there is no element {id}"),
            Self::TooClose => write!(
                f,
                "trim points on one edge must be {MIN_TRIM_GAP_M} m apart"
            ),
            Self::TooMany => write!(f, "a track can have at most {MAX_EDGE_TRIMS} trim points"),
        }
    }
}

impl std::error::Error for TrimError {}

/// Checks `trims` against `layout`, whose element ids are `ids`.
///
/// # Errors
/// A [`TrimError`] for the first problem found.
pub fn check_trims(trims: &[EdgeTrim], ids: &[String], layout: &Layout) -> Result<(), TrimError> {
    if trims.len() > MAX_EDGE_TRIMS {
        return Err(TrimError::TooMany);
    }
    // Step 1: each point's own values, and its place on the road.
    let mut places: Vec<(Side, f64)> = Vec::new();
    for trim in trims {
        if !trim.trim_m.is_finite() || trim.trim_m.abs() > MAX_TRIM_M {
            return Err(TrimError::BadTrim(trim.trim_m));
        }
        if !(0.0..=1.0).contains(&trim.station.fraction) {
            return Err(TrimError::BadFraction(trim.station.fraction));
        }
        let s = station_s(&trim.station, ids, layout)
            .ok_or_else(|| TrimError::NoSuchElement(trim.station.element.clone()))?;
        places.push((trim.side, s));
    }
    // Step 2: points on one edge keep their distance, also across a circuit's start line.
    for side in [Side::Left, Side::Right] {
        let mut at: Vec<f64> = places.iter().filter(|p| p.0 == side).map(|p| p.1).collect();
        at.sort_by(f64::total_cmp);
        let wrap = at
            .first()
            .zip(at.last())
            .map(|(a, b)| a + layout.length_m - b);
        let gaps = at.windows(2).map(|w| w[1] - w[0]);
        let wrapped = wrap.filter(|_| layout.closed && at.len() > 1);
        if gaps.chain(wrapped).any(|g| g < MIN_TRIM_GAP_M) {
            return Err(TrimError::TooClose);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
