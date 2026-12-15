//! The corners of a layout and their apexes, which the racing line negotiates
//! (TRK-4, TRK-5, LINE-1). A port of the web app's `core/geometry/features.ts`.

use super::shapes::Shape;
use super::spec::{ApexType, ElementSpec};

/// Corners turning less than this, in degrees, are treated as straight by the line.
const MIN_CORNER_TURN_DEG: f64 = 1.0;
/// Number of slices used to find a corner's curvature centroid.
const CENTROID_SLICES: usize = 400;
/// Where a chicane's two corners meet, and where a double apex splits, as a fraction of the element.
const HALF: f64 = 0.5;

/// One corner of a layout. A chicane contributes two.
#[derive(Debug, Clone, PartialEq)]
pub struct CornerFeature {
    /// Index of the element the corner belongs to. Two corners with the same index form a chicane.
    pub element: usize,
    /// Centreline distance where the corner starts turning, metres.
    pub start_s: f64,
    /// Centreline distance where the corner stops turning, metres.
    pub end_s: f64,
    /// Centreline distance of each apex, metres: one for a single apex, two for a double apex.
    pub apex_s: Vec<f64>,
    /// +1 for a left turn, -1 for a right turn.
    pub side: f64,
}

/// The curvature-weighted mean of `u` between `from` and `to`: the corner's geometric apex.
fn curvature_centroid(shape: &Shape, from: f64, to: f64) -> f64 {
    // Weighted average of u over evenly spaced slices, using each slice's midpoint.
    let (mut sum, mut weighted) = (0.0, 0.0);
    for i in 0..CENTROID_SLICES {
        let u = from + ((i as f64 + 0.5) / CENTROID_SLICES as f64) * (to - from);
        let w = shape.weight(u).abs();
        sum += w;
        weighted += w * u;
    }
    if sum > 0.0 {
        weighted / sum
    } else {
        HALF * (from + to)
    }
}

/// The corner features of one placed element.
///
/// Zero for straights and near-zero corners, one for a corner, two for a chicane.
pub(super) fn element_corners(
    element: &ElementSpec,
    index: usize,
    start_s: f64,
    length_m: f64,
) -> Vec<CornerFeature> {
    // Step 1: map a fraction of the element to a centreline distance.
    let at = |u: f64| start_s + u * length_m;
    let feature = |from: f64, to: f64, apex_s: Vec<f64>, side: f64| CornerFeature {
        element: index,
        start_s: at(from),
        end_s: at(to),
        apex_s,
        side,
    };
    match Shape::of(element) {
        // Step 2: straights have nothing for the line to negotiate.
        Shape::Straight => Vec::new(),
        // Step 3: a chicane is two short opposite corners, each apex in the middle of its arc.
        Shape::Chicane {
            first,
            lobe_fraction,
            ..
        } => {
            let half = lobe_fraction / 2.0;
            vec![
                feature(0.0, HALF, vec![at(half)], first),
                feature(HALF, 1.0, vec![at(1.0 - half)], -first),
            ]
        }
        // Step 4: a corner has one apex at its curvature centre, or one per half for a double apex.
        shape @ Shape::Corner {
            total_turn, apex, ..
        } => {
            if total_turn.abs() < MIN_CORNER_TURN_DEG.to_radians() {
                return Vec::new();
            }
            let apexes = match apex {
                ApexType::Single => vec![curvature_centroid(&shape, 0.0, 1.0)],
                ApexType::Multi => vec![
                    curvature_centroid(&shape, 0.0, HALF),
                    curvature_centroid(&shape, HALF, 1.0),
                ],
            };
            let side = if total_turn > 0.0 { 1.0 } else { -1.0 };
            vec![feature(
                0.0,
                1.0,
                apexes.into_iter().map(at).collect(),
                side,
            )]
        }
    }
}

#[cfg(test)]
mod tests;
