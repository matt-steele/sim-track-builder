//! The size of one grid slot and of one pit box beside the road (T-281): length along
//! the road and width across it, with their limits, and the check that neighbouring
//! boxes do not overlap. The defaults are the sizes the map and export drew before
//! they were settable.

use super::design::{GridError, GridShape, MAX_STAGGER_SHARE, in_range};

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
    /// Shrinks any box size that overlaps its spacing to fit it, so a save from before
    /// the sizes existed (whose spacings may be below the default sizes) keeps its
    /// grid. Sizes that already fit are untouched, and every spacing's minimum is at
    /// least the matching size's minimum, so the result stays in range.
    #[must_use]
    pub fn fitted_to_spacings(mut self) -> Self {
        // Step 1: each size is capped by the spacing beside it.
        self.slot_length_m = self.slot_length_m.min(self.row_gap_m);
        self.box_length_m = self.box_length_m.min(self.pit_spacing_m);
        self.stagger_m = self.stagger_m.min(self.row_gap_m * MAX_STAGGER_SHARE);
        // Step 2: widths only matter with more than one column.
        if self.columns > 1 {
            self.slot_width_m = self.slot_width_m.min(self.column_gap_m);
        }
        self
    }

    /// Checks each size against its limits, then that none overlaps its spacing.
    ///
    /// # Errors
    /// The first [`GridError`] found.
    pub fn check_sizes(&self) -> Result<(), GridError> {
        let limits = [
            (
                "slotLengthM",
                self.slot_length_m,
                MIN_SLOT_LENGTH_M,
                MAX_SLOT_LENGTH_M,
            ),
            (
                "slotWidthM",
                self.slot_width_m,
                MIN_SLOT_WIDTH_M,
                MAX_SLOT_WIDTH_M,
            ),
            (
                "boxLengthM",
                self.box_length_m,
                MIN_BOX_LENGTH_M,
                MAX_BOX_LENGTH_M,
            ),
            (
                "boxWidthM",
                self.box_width_m,
                MIN_BOX_WIDTH_M,
                MAX_BOX_WIDTH_M,
            ),
        ];
        for (name, value, min, max) in limits {
            in_range(name, value, min, max)?;
        }
        self.check_overlaps()
    }

    /// Checks that boxes of the chosen sizes do not overlap their neighbours: a slot is
    /// no longer than the row spacing, no wider than the column gap (with more than one
    /// column), and a pit box is no longer than the box spacing.
    ///
    /// # Errors
    /// The first [`GridError::Overlap`] found.
    pub fn check_overlaps(&self) -> Result<(), GridError> {
        fits(
            ("stagger", self.stagger_m),
            ("half the row spacing", self.row_gap_m * MAX_STAGGER_SHARE),
            "larger",
        )?;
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
