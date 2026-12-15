//! Verge bands (T-021, SURF-2): a strip of one surface that runs along a road edge at
//! an even width. A band is not a new kind of thing in the document: it is planned
//! here as an ordinary drivable area (two anchors and a row of boundary points all
//! the same distance out), so it saves, edits, exports and validates exactly as any
//! other area, and can be reshaped point by point afterwards.
//!
//! The plan works in centreline distances only, so it is plain arithmetic with no
//! layout: the editor turns the distances into stations.

use super::area::{MAX_OFFSET_M, MAX_POINTS, MIN_OFFSET_M};
use super::check::{AreaError, MIN_SPAN_M};

/// Most distance along the road between two of a band's boundary points, metres.
/// Close enough that the boundary curve keeps an even width round tight corners.
pub const BAND_POINT_SPACING_M: f64 = 8.0;
/// Width a new band gets unless the user picks another, metres.
pub const DEFAULT_BAND_WIDTH_M: f64 = 6.0;
/// Share of a band's length each end's ramp may take at most, so a short band still
/// has a level middle.
const MAX_RAMP_SHARE: f64 = 1.0 / 3.0;

/// Where a band's anchors and boundary points go, as centreline distances.
#[derive(Debug, Clone, PartialEq)]
pub struct BandPlan {
    /// Where the band leaves the road edge, metres along the centreline.
    pub start_s: f64,
    /// Where it comes back, metres along; always past `start_s` (on a circuit it may
    /// pass the lap length when the band runs through the start line).
    pub end_s: f64,
    /// Each boundary point as `(s, out from the edge)`, metres, in driving order.
    pub points: Vec<(f64, f64)>,
}

/// Plans a band from `start_s` to `end_s` (with `end_s > start_s`) that sits
/// `width_m` out from the edge.
///
/// Each end ramps out from the road edge over a stretch as long as the band is wide
/// (a 45 degree end, as painted verges usually have), shortened on short bands so
/// the ramps take at most a third of the length each. Between the ramps the points
/// are spaced evenly, at most [`BAND_POINT_SPACING_M`] apart, or wider when the band
/// is long enough to need more than [`MAX_POINTS`] points.
///
/// # Errors
/// [`AreaError::TooShort`] for a band shorter than [`MIN_SPAN_M`] or running the
/// wrong way, and [`AreaError::BadNumber`] for a width outside the limits a
/// boundary point may have.
pub fn plan_band(start_s: f64, end_s: f64, width_m: f64) -> Result<BandPlan, AreaError> {
    // Step 1: check the numbers before planning anything.
    let finite = start_s.is_finite() && end_s.is_finite();
    if !finite || !(MIN_OFFSET_M..=MAX_OFFSET_M).contains(&width_m) {
        return Err(AreaError::BadNumber);
    }
    let length = end_s - start_s;
    if length < MIN_SPAN_M {
        return Err(AreaError::TooShort);
    }
    // Step 2: the ramps at each end, then the level stretch between them.
    let ramp = width_m.min(length * MAX_RAMP_SHARE);
    let (first, last) = (start_s + ramp, end_s - ramp);
    // Step 3: evenly spaced points from `first` to `last`, both included.
    let gaps = point_gaps(last - first);
    let points = (0..=gaps)
        .map(|k| (first + (last - first) * k as f64 / gaps as f64, width_m))
        .collect();
    Ok(BandPlan {
        start_s,
        end_s,
        points,
    })
}

/// How many gaps split a level stretch `span_m` long: enough to keep points at most
/// [`BAND_POINT_SPACING_M`] apart, at least one (so the band has two points), and
/// few enough that the band keeps within [`MAX_POINTS`].
fn point_gaps(span_m: f64) -> usize {
    // The float-to-int cast saturates, and the span is already bounded by the lap.
    let wanted = (span_m / BAND_POINT_SPACING_M).ceil().max(1.0) as usize;
    wanted.min(MAX_POINTS - 1)
}

/// Sets every point of a boundary to `width_m` out from the edge, leaving their
/// places and heights alone. Used to give any area one even width.
///
/// # Errors
/// [`AreaError::BadNumber`] for a width outside the limits a point may have.
pub fn even_width(points: &mut [super::BoundaryPoint], width_m: f64) -> Result<(), AreaError> {
    if !(MIN_OFFSET_M..=MAX_OFFSET_M).contains(&width_m) {
        return Err(AreaError::BadNumber);
    }
    for point in points {
        point.offset_m = width_m;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
