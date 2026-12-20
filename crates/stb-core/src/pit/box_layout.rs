//! How pit boxes are laid out (T-280): which row and column each box number holds, where
//! each column sits across the lane, and the rectangle a box covers. Rows run along the
//! lane and columns across it, as on the start grid. Boxes are numbered from the pit exit (P1
//! is the box nearest it), a row at a time, P1 in the first column; stagger (T-282) builds on
//! [`column_of`], [`row_of`] and [`COLUMN_SHARES`] without changing the callers.

use super::check::{PitError, in_range};
use super::markings::{
    BOX_LENGTH_RANGE_M, BOX_WIDTH_RANGE_M, DEFAULT_BOX_LENGTH_M, DEFAULT_BOX_WIDTH_M,
};
use super::spec::PitLaneSpec;
use crate::layout::{Pose, offset_point};
use std::ops::RangeInclusive;

/// Most columns of boxes a lane can hold. Raising it needs one more [`COLUMN_SHARES`] entry.
pub const MAX_COLUMNS: usize = 2;
/// Columns a new lane starts with: one line of boxes, as before columns existed.
pub const DEFAULT_COLUMNS: usize = 1;
/// Most columns a lane may be set to now (T-281); a new lane starts with one.
pub const ACTIVE_COLUMNS: usize = 2;
/// Where each column's centre line sits across the lane, as a share of the lane's half
/// width from the centre line towards the garage side. The first entry is the P1 column.
pub const COLUMN_SHARES: [f64; MAX_COLUMNS] = [0.5, -0.5];
/// A whole lane width as a share of its half width.
const FULL_WIDTH_SHARE: f64 = 2.0;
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

/// The share of the half width between the two closest of the first `columns` columns'
/// centre lines; multiply by the half width for the room one box has across the lane.
/// One column has the whole lane, so its pitch is a full width (2 shares of half width).
#[must_use]
pub fn column_pitch_share(columns: usize) -> f64 {
    let used = columns.clamp(DEFAULT_COLUMNS, MAX_COLUMNS);
    let mut shares = COLUMN_SHARES[..used].to_vec();
    shares.sort_by(f64::total_cmp);
    shares
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .fold(FULL_WIDTH_SHARE, f64::min)
}

/// How many rows `fit` boxes fill with `columns` columns (the last row may be part full).
#[must_use]
pub fn rows_used(fit: usize, columns: usize) -> usize {
    fit.div_ceil(columns.max(1))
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

/// `size_m` kept inside `range`; zero (the old "no outline"), a negative or NaN reads as `default_m`.
fn fitted_size(size_m: f64, range: &RangeInclusive<f64>, default_m: f64) -> f64 {
    if size_m > 0.0 {
        size_m.clamp(*range.start(), *range.end())
    } else {
        default_m
    }
}

impl PitLaneSpec {
    /// The room one column has across the lane, metres, at the body's narrowest element.
    #[must_use]
    pub fn column_pitch_m(&self) -> f64 {
        let narrowest = self
            .elements
            .iter()
            .map(|e| e.spec.width_m())
            .fold(f64::INFINITY, f64::min);
        narrowest / 2.0 * column_pitch_share(self.boxes.effective_columns())
    }

    /// With two or more columns, a box and its neighbour across the lane must not touch.
    pub(super) fn check_columns_fit(&self) -> Result<(), PitError> {
        let most = ACTIVE_COLUMNS as f64;
        in_range(
            "the number of pit box columns",
            self.boxes.columns as f64,
            &(1.0..=most),
        )?;
        let width_m = self.markings.box_width_m;
        let pitch_m = self.column_pitch_m();
        if self.boxes.effective_columns() > DEFAULT_COLUMNS && width_m + MIN_BOX_GAP_M > pitch_m {
            return Err(PitError::BoxesTooWide { width_m, pitch_m });
        }
        Ok(())
    }

    /// Brings a saved lane's box size inside today's rules (T-280): a size out of range
    /// is clamped (zero reads as the default), and a box too long for its row spacing is
    /// shortened to fit. Boxes never move, so an old save keeps its pit lane.
    pub fn migrate_box_size(&mut self) {
        let m = &mut self.markings;
        m.box_width_m = fitted_size(m.box_width_m, &BOX_WIDTH_RANGE_M, DEFAULT_BOX_WIDTH_M);
        let length = fitted_size(m.box_length_m, &BOX_LENGTH_RANGE_M, DEFAULT_BOX_LENGTH_M);
        // Leave the least gap before the next row, but never go under the shortest box.
        let longest = (self.boxes.spacing_m - MIN_BOX_GAP_M).max(*BOX_LENGTH_RANGE_M.start());
        m.box_length_m = length.min(longest);
        // A saved lane with columns whose boxes would touch across the lane gets narrower
        // boxes rather than being refused, so it still opens (never below the narrowest box).
        // One column is never refused, so its boxes keep their width.
        if self.boxes.effective_columns() > DEFAULT_COLUMNS {
            let across = self.column_pitch_m() - MIN_BOX_GAP_M;
            let widest = across.max(*BOX_WIDTH_RANGE_M.start());
            self.markings.box_width_m = self.markings.box_width_m.min(widest);
        }
    }
}

#[cfg(test)]
mod tests;
