//! How pit boxes are laid out (T-280): which row and column each box number holds, where
//! each column sits across the lane, and the rectangle a box covers. Rows run along the
//! lane and columns across it, as on the start grid. Only one column is in use today; a
//! second column, the P1 column and stagger build on [`column_of`], [`row_of`] and
//! [`COLUMN_SHARES`] without changing the callers.

use crate::layout::{Pose, offset_point};

/// Most columns of boxes a lane can hold. Raising it needs one more [`COLUMN_SHARES`] entry.
pub const MAX_COLUMNS: usize = 2;
/// Columns of boxes a lane holds now (one line, as before this layout existed).
pub const ACTIVE_COLUMNS: usize = 1;
/// Where each column's centre line sits across the lane, as a share of the lane's half
/// width from the centre line towards the garage side. The first entry is the P1 column.
pub const COLUMN_SHARES: [f64; MAX_COLUMNS] = [0.5, -0.5];
/// Least clear gap between one box and the next row's, metres.
pub const MIN_BOX_GAP_M: f64 = 1.0;

/// The row (a set across the lane) of box `index`, counting from 0, with `columns` columns.
#[must_use]
pub fn row_of(index: usize, columns: usize) -> usize {
    index / columns.max(1)
}

/// The column of box `index`, counting from 0, with `columns` columns; 0 is the P1 column.
#[must_use]
pub fn column_of(index: usize, columns: usize) -> usize {
    index % columns.max(1)
}

/// How many boxes fit when `rows_fit` rows do, with `columns` columns.
#[must_use]
pub fn boxes_in_rows(rows_fit: usize, columns: usize) -> usize {
    rows_fit.saturating_mul(columns.max(1))
}

/// The share of the half width where `column` sits across the lane (see [`COLUMN_SHARES`]).
/// A column past the last one is placed with the last.
#[must_use]
pub fn column_share(column: usize) -> f64 {
    COLUMN_SHARES[column.min(MAX_COLUMNS - 1)]
}

/// The four corners of a box `length_m` along the lane by `width_m` across, centred on
/// `pose`, in order round the rectangle.
#[must_use]
pub fn box_corners(pose: &Pose, length_m: f64, width_m: f64) -> [(f64, f64); 4] {
    let (half_l, half_w) = (length_m / 2.0, width_m / 2.0);
    // Each corner is a step along the lane's heading, then a step across it.
    [
        (-half_l, half_w),
        (half_l, half_w),
        (half_l, -half_w),
        (-half_l, -half_w),
    ]
    .map(|(along, across)| {
        let ahead = Pose {
            x: pose.x + along * pose.heading.cos(),
            y: pose.y + along * pose.heading.sin(),
            heading: pose.heading,
        };
        offset_point(&ahead, across)
    })
}

#[cfg(test)]
mod tests;
