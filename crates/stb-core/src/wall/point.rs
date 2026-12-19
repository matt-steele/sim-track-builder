//! A wall's curve points (T-022): places along it where the user sets the wall's gap
//! from the road edge by hand, to fine-tune its line. The wall keeps its own gap at
//! both ends, and between them its gap follows a smooth curve through the points that
//! never overshoots them (so a point can never push the wall past where it was put).

use serde::{Deserialize, Serialize};

use crate::layout::Station;
use crate::surface::{Ends, MonotoneCubic};

/// Most curve points one wall may have.
pub const MAX_WALL_POINTS: usize = 32;
/// Closest two curve points, or a point and a wall end, may be along the wall, metres.
pub const MIN_POINT_GAP_M: f64 = 2.0;

/// One curve point: a place along the wall and the gap the wall keeps there.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WallPoint {
    /// Where on the track the point lies, anchored to an element like a wall's ends.
    pub station: Station,
    /// The wall's gap from the road edge at the point, metres.
    pub offset_m: f64,
}

impl WallPoint {
    /// A point at `station` with gap `offset_m`.
    #[must_use]
    pub fn new(station: Station, offset_m: f64) -> Self {
        Self { station, offset_m }
    }
}

/// A wall's gap from the road edge along its stretch, from its end gap and its points.
#[derive(Debug, Clone, PartialEq)]
pub struct OffsetCurve {
    /// The gap at both ends, and the whole wall's gap when there are no points.
    base_m: f64,
    /// The curve through the ends and the points; `None` with no points.
    curve: Option<MonotoneCubic>,
}

impl OffsetCurve {
    /// A level gap of `base_m` along the whole wall.
    #[must_use]
    pub fn level(base_m: f64) -> Self {
        Self {
            base_m,
            curve: None,
        }
    }

    /// The gap curve for a wall `length_m` long whose ends keep `base_m` and whose points
    /// are `(distance from the start, gap)` pairs, each inside the wall.
    #[must_use]
    pub fn new(base_m: f64, length_m: f64, points: &[(f64, f64)]) -> Self {
        if points.is_empty() {
            return Self::level(base_m);
        }
        // Step 1: the two ends, then the points between them.
        let mut knots = vec![(0.0, base_m), (length_m, base_m)];
        knots.extend_from_slice(points);
        // Step 2: a curve through them; bad knots (equal places) fall back to level.
        let curve = MonotoneCubic::new(&knots, Ends::Clamped).ok();
        Self { base_m, curve }
    }

    /// The gap `along_m` metres from the wall's start.
    #[must_use]
    pub fn at(&self, along_m: f64) -> f64 {
        self.curve
            .as_ref()
            .map_or(self.base_m, |c| c.value(along_m))
    }
}

#[cfg(test)]
mod tests;
