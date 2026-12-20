//! The size of one grid slot and of one pit box beside the road (T-281): length along
//! the road and width across it, with their limits, and the check that neighbouring
//! boxes do not overlap. The defaults are the sizes the map and export drew before
//! they were settable.

use super::design::{GridError, GridShape};

/// Shortest grid slot along the road, metres.
pub const MIN_SLOT_LENGTH_M: f64 = 2.0;
/// Longest grid slot along the road, metres.
pub const MAX_SLOT_LENGTH_M: f64 = 8.0;
/// Length of a grid slot on a new track, metres (the legs behind the front bar).
pub const DEFAULT_SLOT_LENGTH_M: f64 = 3.0;

/// Narrowest grid slot across the road, metres.
pub const MIN_SLOT_WIDTH_M: f64 = 1.5;
/// Widest grid slot across the road, metres.
pub const MAX_SLOT_WIDTH_M: f64 = 4.0;
/// Width of a grid slot on a new track, metres (about a car's).
pub const DEFAULT_SLOT_WIDTH_M: f64 = 2.0;

/// Shortest pit box beside the road, along it, metres.
pub const MIN_BOX_LENGTH_M: f64 = 3.0;
/// Longest pit box beside the road, along it, metres.
pub const MAX_BOX_LENGTH_M: f64 = 12.0;
/// Length of a pit box beside the road on a new track, metres.
pub const DEFAULT_BOX_LENGTH_M: f64 = 6.0;

/// Narrowest pit box beside the road, across it, metres.
pub const MIN_BOX_WIDTH_M: f64 = 2.0;
/// Widest pit box beside the road, across it, metres.
pub const MAX_BOX_WIDTH_M: f64 = 6.0;
/// Width of a pit box beside the road on a new track, metres.
pub const DEFAULT_BOX_WIDTH_M: f64 = 3.0;

/// `Ok` when `size` fits in `gap`, else the overlap error naming both with `what`
/// (`longer` or `wider`).
fn fits(
    (size_name, size_m): (&'static str, f64),
    (gap_name, gap_m): (&'static str, f64),
    what: &'static str,
) -> Result<(), GridError> {
    if size_m <= gap_m {
        Ok(())
    } else {
        Err(GridError::Overlap {
            size: size_name,
            size_m,
            gap: gap_name,
            gap_m,
            what,
        })
    }
}

impl GridShape {
    /// Checks that boxes of the chosen sizes do not overlap their neighbours: a slot is
    /// no longer than the row spacing, no wider than the column gap (with more than one
    /// column), and a pit box is no longer than the box spacing.
    ///
    /// # Errors
    /// The first [`GridError::Overlap`] found.
    pub fn check_overlaps(&self) -> Result<(), GridError> {
        fits(
            ("slot length", self.slot_length_m),
            ("row spacing", self.row_gap_m),
            "longer",
        )?;
        if self.columns > 1 {
            fits(
                ("slot width", self.slot_width_m),
                ("gap between columns", self.column_gap_m),
                "wider",
            )?;
        }
        fits(
            ("pit box length", self.box_length_m),
            ("pit box spacing", self.pit_spacing_m),
            "longer",
        )
    }
}

#[cfg(test)]
mod tests;
