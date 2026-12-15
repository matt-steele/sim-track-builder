//! Checks that an area can be built: usable numbers, anchors that make a real
//! stretch of road edge, control points apart from each other, and a boundary that
//! stays off the road and never crosses itself.

use std::fmt;

use super::area::{MAX_HEIGHT_OFFSET_M, MAX_OFFSET_M, MAX_POINTS, MIN_OFFSET_M, RunoffArea};
use crate::layout::{Layout, PlanPoint};

/// Shortest stretch of road edge an area may be anchored along, metres.
pub const MIN_SPAN_M: f64 = 2.0;
/// Closest two neighbouring knots of a boundary may be, metres.
pub const MIN_POINT_GAP_M: f64 = 0.5;
/// How far a boundary may stray onto the road before it counts as crossing it, metres.
pub const ROAD_TOLERANCE_M: f64 = 0.05;

/// Why an area could not be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AreaError {
    /// An anchor or point sits on an element the layout does not have; holds its id.
    UnknownElement(String),
    /// A fraction, offset or height is not a usable number, or out of range.
    BadNumber,
    /// The area has no control points, or more than [`MAX_POINTS`].
    PointCount,
    /// The anchors are too close together, or (on an open section) in the wrong order.
    TooShort,
    /// Two neighbouring knots of the boundary are closer than [`MIN_POINT_GAP_M`].
    PointsTooClose,
    /// The boundary runs over a road.
    CrossesRoad,
    /// The boundary crosses itself or the road edge it is anchored to.
    SelfIntersects,
}

impl fmt::Display for AreaError {
    /// A one-line description for the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::UnknownElement(id) => write!(f, "the area sits on element {id}, which is gone"),
            Self::BadNumber => write!(f, "an area point has a value out of range"),
            Self::PointCount => write!(f, "an area needs 1 to {MAX_POINTS} boundary points"),
            Self::TooShort => write!(
                f,
                "an area's ends must be at least {MIN_SPAN_M:.0} m apart along the road, in driving order"
            ),
            Self::PointsTooClose => write!(
                f,
                "an area's boundary points must be at least {MIN_POINT_GAP_M} m apart"
            ),
            Self::CrossesRoad => write!(f, "an area's boundary runs over the road"),
            Self::SelfIntersects => write!(f, "an area's boundary crosses itself"),
        }
    }
}

impl std::error::Error for AreaError {}

/// Checks the area's numbers: fractions in 0 to 1, offsets and heights finite and in
/// range, and 1 to [`MAX_POINTS`] points.
///
/// # Errors
/// [`AreaError::PointCount`] or [`AreaError::BadNumber`].
pub(super) fn check_numbers(area: &RunoffArea) -> Result<(), AreaError> {
    if area.points.is_empty() || area.points.len() > MAX_POINTS {
        return Err(AreaError::PointCount);
    }
    let fractions_ok = area.stations().all(|s| (0.0..=1.0).contains(&s.fraction));
    let points_ok = area.points.iter().all(|p| {
        (MIN_OFFSET_M..=MAX_OFFSET_M).contains(&p.offset_m)
            && p.height_offset_m.is_finite()
            && p.height_offset_m.abs() <= MAX_HEIGHT_OFFSET_M
    });
    if fractions_ok && points_ok {
        Ok(())
    } else {
        Err(AreaError::BadNumber)
    }
}

/// Distance between two plan points, metres.
fn distance(a: PlanPoint, b: PlanPoint) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Checks that neighbouring knots are at least [`MIN_POINT_GAP_M`] apart.
///
/// # Errors
/// [`AreaError::PointsTooClose`].
pub(super) fn check_gaps(knots: &[PlanPoint]) -> Result<(), AreaError> {
    if knots
        .windows(2)
        .all(|w| distance(w[0], w[1]) >= MIN_POINT_GAP_M)
    {
        Ok(())
    } else {
        Err(AreaError::PointsTooClose)
    }
}

/// Checks that no boundary sample but the two anchors lies on any part of the road.
///
/// # Errors
/// [`AreaError::CrossesRoad`].
pub(super) fn check_off_road(outer: &[PlanPoint], layout: &Layout) -> Result<(), AreaError> {
    // The anchors sit on the edge by design, so only the samples between them count.
    let inner = outer.get(1..outer.len().saturating_sub(1)).unwrap_or(&[]);
    let on_road = inner.iter().any(|&(x, y)| {
        let (s, offset) = layout.position_of(x, y, None);
        offset.abs() < layout.track_at(s).half_width - ROAD_TOLERANCE_M
    });
    if on_road {
        Err(AreaError::CrossesRoad)
    } else {
        Ok(())
    }
}

/// Twice the signed area of triangle `a b c`: positive when it turns left.
fn turn(a: PlanPoint, b: PlanPoint, c: PlanPoint) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

/// Whether segments `a b` and `c d` cross at a point inside both (touching ends do not count).
fn segments_cross(a: PlanPoint, b: PlanPoint, c: PlanPoint, d: PlanPoint) -> bool {
    // Each segment's ends lie strictly on opposite sides of the other.
    let (d1, d2) = (turn(c, d, a), turn(c, d, b));
    let (d3, d4) = (turn(a, b, c), turn(a, b, d));
    d1 * d2 < 0.0 && d3 * d4 < 0.0
}

/// Checks that the closed polygon `ring` (last point joins the first) never crosses itself.
///
/// # Errors
/// [`AreaError::SelfIntersects`].
pub(super) fn check_simple(ring: &[PlanPoint]) -> Result<(), AreaError> {
    let count = ring.len();
    let edge = |i: usize| (ring[i], ring[(i + 1) % count]);
    for first in 0..count {
        // Neighbouring edges share a corner, so they are skipped.
        for second in first + 2..count {
            if first == 0 && second == count - 1 {
                continue;
            }
            let ((start_a, end_a), (start_b, end_b)) = (edge(first), edge(second));
            if segments_cross(start_a, end_a, start_b, end_b) {
                return Err(AreaError::SelfIntersects);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
