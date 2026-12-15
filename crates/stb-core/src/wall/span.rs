//! Where a wall lies on a built layout: the stretch of centreline distance it covers,
//! and whether it fits there (long enough, not folded inside a tight turn).

use super::spec::{Wall, WallError};
use crate::layout::{Layout, station_s};

/// Shortest a wall may be along the centreline, metres.
pub const MIN_WALL_LENGTH_M: f64 = 1.0;
/// Largest share of a turn's radius the wall's far face may reach inside it. At 1
/// the face would meet the turn's centre and fold back on itself; this keeps a margin.
const MAX_INSIDE_REACH: f64 = 0.95;

/// The stretch of centreline a wall covers, metres from the layout's start. On a
/// circuit a wall that runs over the start line has `to_s` past the lap length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallSpan {
    /// Where it starts.
    pub from_s: f64,
    /// Where it ends; always after `from_s`.
    pub to_s: f64,
}

impl WallSpan {
    /// Its length along the centreline, metres.
    #[must_use]
    pub fn length_m(&self) -> f64 {
        self.to_s - self.from_s
    }

    /// Distances from `from_s` to `to_s`, both included, evenly spaced at most
    /// `step_m` apart (at least two).
    #[must_use]
    pub fn distances(&self, step_m: f64) -> Vec<f64> {
        // Even steps, so the last one lands exactly on the end.
        let count = (self.length_m() / step_m.max(f64::EPSILON)).ceil().max(1.0) as usize;
        (0..=count)
            .map(|k| self.from_s + self.length_m() * k as f64 / count as f64)
            .collect()
    }
}

/// A distance that may run past a circuit's start line, folded back onto the lap.
#[must_use]
pub fn on_lap(s: f64, layout: &Layout) -> f64 {
    if layout.closed && layout.length_m > 0.0 {
        s.rem_euclid(layout.length_m)
    } else {
        s
    }
}

/// Where `wall` lies on `layout`, whose element ids are `ids`.
///
/// # Errors
/// A [`WallError`] when the wall's values are bad, a station is not on this track,
/// it runs backwards on an open track, is too short, or folds inside a turn.
pub fn wall_span(wall: &Wall, ids: &[String], layout: &Layout) -> Result<WallSpan, WallError> {
    wall.check()?;
    // Step 1: both ends as distances along the centreline.
    let distance = |station| {
        station_s(station, ids, layout)
            .ok_or_else(|| WallError::NoSuchElement(station.element.clone()))
    };
    let (from_s, mut to_s) = (distance(&wall.start)?, distance(&wall.end)?);
    // Step 2: an end at or before the start runs over the start line of a circuit.
    if to_s <= from_s {
        if !layout.closed {
            return Err(WallError::Backwards);
        }
        to_s += layout.length_m;
    }
    let span = WallSpan { from_s, to_s };
    if span.length_m() < MIN_WALL_LENGTH_M {
        return Err(WallError::TooShort(span.length_m()));
    }
    // Step 3: the far face must stay short of each inside turn's centre.
    let reach = |s: f64| {
        let sample = layout.track_at(on_lap(s, layout));
        let far_m = sample.half_width + wall.offset_m + wall.kind.thickness_m();
        far_m * sample.curvature * wall.side.sign()
    };
    if span
        .distances(layout.sample_step_m())
        .into_iter()
        .any(|s| reach(s) >= MAX_INSIDE_REACH)
    {
        return Err(WallError::TooFarInside);
    }
    Ok(span)
}

#[cfg(test)]
mod tests;
