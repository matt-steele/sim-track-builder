//! How one pit lane sample sits on the ground (T-144): the ground's heights across
//! the lane on the profile's columns, as a banking between the edges plus the shape
//! the ground makes over it, and how clear of the main road it lies.

use crate::layout::PlanPoint;
use crate::pit::export::Ground;
use crate::surface::{CrossProfile, PROFILE_COLUMNS, column_u};
use crate::track::Frame;

/// Narrowest lane that is fitted across its width, metres; a narrower one (a pointed
/// tip) has no width to fit and sits level on the ground at its centre.
const MIN_FIT_WIDTH_M: f64 = 1e-6;

/// The ground under one lane sample.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Fit {
    /// The ground's height under the centre on the straight line between the edges, metres.
    pub height: f64,
    /// Rise per metre towards the frame's side along that line (the banking).
    pub slope: f64,
    /// The ground's own shape above that line, as a cross-section.
    pub shape: CrossProfile,
    /// How far the column nearest the main road lies beyond its edge, metres; 0
    /// where the lane touches the road.
    pub clearance_m: f64,
    /// The highest the ground stands under any column, metres (what a lane crossing
    /// the track must clear, T-086).
    pub top: f64,
}

/// The plan point `lateral` metres from `frame`'s centre, positive towards its side.
pub(super) fn plan_edge(frame: &Frame, lateral: f64) -> PlanPoint {
    let at = frame.position + frame.side * lateral;
    (at.x, -at.z)
}

/// Metres from the centre of column `j` on a lane `left` and `right` metres either
/// side (column 0 is the left edge, positive lateral).
fn column_lateral(j: usize, left: f64, right: f64) -> f64 {
    // Columns left of centre scale by the left half-width, the rest by the right.
    let u = column_u(j);
    if u <= 0.0 { -u * left } else { -u * right }
}

/// The ground under the level frame `frame`, fitted across its width.
pub(super) fn fit(frame: &Frame, ground: Ground) -> Fit {
    let (left, right) = (frame.half_width_left, frame.half_width_right);
    let sample = |lateral: f64| {
        let (x, y) = plan_edge(frame, lateral);
        (ground.height(x, y), ground.off_road_m(x, y))
    };
    // A lane with no width is held level at its centre.
    if left + right < MIN_FIT_WIDTH_M {
        let (height, clearance_m) = sample(0.0);
        let shape = CrossProfile::FLAT;
        return Fit {
            height,
            slope: 0.0,
            shape,
            clearance_m,
            top: height,
        };
    }
    // The ground at every column, and the straight line between the edge columns.
    let columns: Vec<(f64, f64, f64)> = (0..PROFILE_COLUMNS)
        .map(|j| {
            let lateral = column_lateral(j, left, right);
            let (h, off_road) = sample(lateral);
            (lateral, h, off_road)
        })
        .collect();
    let (left_m, right_m) = (columns[0].1, columns[PROFILE_COLUMNS - 1].1);
    let slope = (left_m - right_m) / (left + right);
    let height = right_m + slope * right;
    // What stands above that line, as fractions of the mean half-width.
    let scale = f64::midpoint(left, right);
    let shape = CrossProfile::from_columns(std::array::from_fn(|j| {
        let (lateral, h, _) = columns[j];
        (h - (height + slope * lateral)) / scale
    }));
    let clearance_m = columns.iter().map(|c| c.2).fold(f64::INFINITY, f64::min);
    let top = columns
        .iter()
        .map(|c| c.1)
        .fold(f64::NEG_INFINITY, f64::max);
    Fit {
        height,
        slope,
        shape,
        clearance_m,
        top,
    }
}

#[cfg(test)]
mod tests;
