//! Where a wall lies on a built layout: the stretch of centreline distance it covers,
//! and whether it fits there (long enough, not folded inside a tight turn).

use super::point::{MIN_POINT_GAP_M, OffsetCurve};
use super::spec::{Wall, WallError};
use crate::layout::{Layout, Station, station_s};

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

/// A wall's stretch with its gap from the road edge along it.
#[derive(Debug, Clone, PartialEq)]
pub struct WallFit {
    /// The stretch of centreline it covers.
    pub span: WallSpan,
    /// Its gap from the road edge along the stretch.
    pub gap: OffsetCurve,
}

impl WallFit {
    /// The wall's gap from the road edge at centreline distance `s` (which may run
    /// past a circuit's start line, like the span's `to_s`), metres.
    #[must_use]
    pub fn gap_at(&self, s: f64) -> f64 {
        self.gap.at(s - self.span.from_s)
    }
}

/// Sorts `points` along the wall and checks each is inside it, `MIN_POINT_GAP_M` clear of
/// the ends and of its neighbours.
fn check_points(points: &mut [(f64, f64)], length_m: f64) -> Result<(), WallError> {
    // A wall with no points has nothing to space out, however short it is.
    if points.is_empty() {
        return Ok(());
    }
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Step 1: the places along the wall, with both ends as neighbours.
    let places = std::iter::once(0.0)
        .chain(points.iter().map(|p| p.0))
        .chain(std::iter::once(length_m))
        .collect::<Vec<_>>();
    // Step 2: every neighbouring pair must be far enough apart.
    if places.windows(2).any(|w| w[1] - w[0] < MIN_POINT_GAP_M) {
        return Err(WallError::BadPoint);
    }
    Ok(())
}

/// Where `wall` lies on `layout`, whose element ids are `ids`.
///
/// # Errors
/// A [`WallError`] when the wall's values are bad, a station is not on this track,
/// it runs backwards on an open track, is too short, or folds inside a turn.
pub fn wall_span(wall: &Wall, ids: &[String], layout: &Layout) -> Result<WallSpan, WallError> {
    wall_fit(wall, ids, layout).map(|fit| fit.span)
}

/// Where `wall` lies on `layout` and its gap from the road edge along that stretch,
/// as [`wall_span`] checks them.
///
/// # Errors
/// As [`wall_span`], and [`WallError::BadPoint`] for curve points off the wall or too
/// close together.
pub fn wall_fit(wall: &Wall, ids: &[String], layout: &Layout) -> Result<WallFit, WallError> {
    wall.check()?;
    // Step 1: the stretch, then the gap curve through the curve points.
    let span = end_span(wall, ids, layout)?;
    let mut points = Vec::new();
    for point in &wall.points {
        let at = station_distance(&point.station, ids, layout)?;
        // A circuit's point may lie before the start station: it is one lap on.
        let along = if layout.closed {
            (at - span.from_s).rem_euclid(layout.length_m)
        } else {
            at - span.from_s
        };
        points.push((along, point.offset_m));
    }
    check_points(&mut points, span.length_m())?;
    let gap = OffsetCurve::new(wall.offset_m, span.length_m(), &points);
    // Step 2: the far face must stay short of each inside turn's centre.
    let reach = |s: f64| {
        let sample = layout.track_at(on_lap(s, layout));
        let far_m = sample.edge_m(wall.side) + gap.at(s - span.from_s) + wall.kind.thickness_m();
        far_m * sample.curvature * wall.side.sign()
    };
    if span
        .distances(layout.sample_step_m())
        .into_iter()
        .any(|s| reach(s) >= MAX_INSIDE_REACH)
    {
        return Err(WallError::TooFarInside);
    }
    Ok(WallFit { span, gap })
}

/// The centreline distance of `station`, or the error for an element not on the track.
fn station_distance(station: &Station, ids: &[String], layout: &Layout) -> Result<f64, WallError> {
    station_s(station, ids, layout).ok_or_else(|| WallError::NoSuchElement(station.element.clone()))
}

/// The stretch between the wall's two ends.
fn end_span(wall: &Wall, ids: &[String], layout: &Layout) -> Result<WallSpan, WallError> {
    // Step 1: both ends as distances along the centreline.
    let from_s = station_distance(&wall.start, ids, layout)?;
    let mut to_s = station_distance(&wall.end, ids, layout)?;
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
    Ok(span)
}

#[cfg(test)]
mod tests;
