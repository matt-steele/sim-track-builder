//! The saved description of the grid and the pit boxes beside the road: how many of
//! each, and their shape (columns, spacing, stagger, pole side, setback, pit side and
//! spacing). Field names are camelCase, as the other `.stbtrack` fields (`grid` in a
//! save). Every limit is a named constant so the editor can show it.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::nudge::{NO_NUDGES, Nudge, Nudges, all_none};
use super::sizes::{
    DEFAULT_BOX_LENGTH_M, DEFAULT_BOX_WIDTH_M, DEFAULT_SLOT_LENGTH_M, DEFAULT_SLOT_WIDTH_M,
};
use crate::pit::Side;

/// Most grid slots and pit boxes AC supports (`AC_START_0` to `AC_START_23`).
pub const MAX_SLOTS: usize = 24;
/// Fewest grid slots or pit boxes a track can have.
pub const MIN_SLOTS: usize = 1;
/// Grid slots a new track asks for.
pub const DEFAULT_GRID_SLOTS: usize = 12;
/// Pit boxes a new track asks for.
pub const DEFAULT_PIT_BOXES: usize = 12;

/// Fewest columns across the grid (single file).
pub const MIN_COLUMNS: usize = 1;
/// Most columns across the grid (three abreast, as on some oval grids).
pub const MAX_COLUMNS: usize = 3;
/// Columns a new grid has: two, as on most road course grids.
pub const DEFAULT_COLUMNS: usize = 2;

/// Shortest gap between slots in the same column, metres: one car length and a bit.
pub const MIN_ROW_GAP_M: f64 = 5.0;
/// Longest gap between slots in the same column, metres.
pub const MAX_ROW_GAP_M: f64 = 30.0;
/// Gap between slots in the same column on a new grid, metres.
pub const DEFAULT_ROW_GAP_M: f64 = 8.0;

/// Least an even-numbered column drops back, metres (side by side in effect).
pub const MIN_STAGGER_M: f64 = 0.0;
/// Most the stagger can be, as a share of the row spacing: half of it, so a dropped
/// slot never passes the midpoint between two slots of the other column.
pub const MAX_STAGGER_SHARE: f64 = 0.5;
/// Stagger on a new grid, metres: half of [`DEFAULT_ROW_GAP_M`], as on a real grid.
pub const DEFAULT_STAGGER_M: f64 = DEFAULT_ROW_GAP_M * MAX_STAGGER_SHARE;

/// Narrowest gap between neighbouring grid columns, metres: one car width and a bit.
pub const MIN_COLUMN_GAP_M: f64 = 2.0;
/// Widest gap between neighbouring grid columns, metres.
pub const MAX_COLUMN_GAP_M: f64 = 8.0;
/// Gap between the two columns of a new grid, metres (each 3 m off the centreline).
pub const DEFAULT_COLUMN_GAP_M: f64 = 6.0;

/// Shortest distance from the start line back to the pole slot, metres.
pub const MIN_SETBACK_M: f64 = 1.0;
/// Longest distance from the start line back to the pole slot, metres.
pub const MAX_SETBACK_M: f64 = 50.0;
/// Distance from the start line back to the pole slot on a new grid, metres.
pub const DEFAULT_SETBACK_M: f64 = 8.0;

/// Shortest gap between neighbouring pit boxes, metres.
pub const MIN_PIT_SPACING_M: f64 = 4.0;
/// Longest gap between neighbouring pit boxes, metres.
pub const MAX_PIT_SPACING_M: f64 = 30.0;
/// Gap between neighbouring pit boxes on a new track, metres.
pub const DEFAULT_PIT_SPACING_M: f64 = 8.0;

/// Nearest the pit boxes may sit to the road edge, metres, so a parked car is clear of it.
pub const MIN_PIT_OFFSET_M: f64 = 3.0;
/// Furthest the pit boxes may sit from the road edge, metres.
pub const MAX_PIT_OFFSET_M: f64 = 50.0;
/// How far a new track's pit boxes sit outside the road edge, metres.
pub const DEFAULT_PIT_OFFSET_M: f64 = 10.0;

/// Furthest behind the start line the first pit box may be, metres, as a negative
/// distance past the line (T-074). Behind the line the boxes sit beside the grid.
pub const MIN_PIT_FIRST_M: f64 = -150.0;
/// Furthest past the start line the first pit box may be, metres.
pub const MAX_PIT_FIRST_M: f64 = 300.0;
/// How far past the start line a new track's first pit box is, metres.
pub const DEFAULT_PIT_FIRST_M: f64 = 20.0;

/// How each row of the grid is laid out across the road.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RowStyle {
    /// Each column sits further back than the one before, by an equal share of the
    /// row gap, as on a real road course grid.
    Staggered,
    /// The slots of a row sit side by side, level across the road, as on some oval grids.
    SideBySide,
}

/// Why a grid design is not valid; holds the field's save name and the bad value.
#[derive(Debug, Clone, PartialEq)]
pub enum GridError {
    /// A count (slots, boxes or columns) is out of its range.
    BadCount(&'static str, usize),
    /// A distance is not a number in its range.
    BadDistance(&'static str, f64),
    /// A box is too big for the spacing beside it (T-281): `size` is longer or wider
    /// (`what`) than `gap`, so neighbouring boxes would overlap.
    Overlap {
        /// Name of the size, for the sentence.
        size: &'static str,
        /// The size, metres.
        size_m: f64,
        /// Name of the spacing it must fit in.
        gap: &'static str,
        /// The spacing, metres.
        gap_m: f64,
        /// How the size exceeds it: `longer` or `wider`.
        what: &'static str,
    },
}

impl fmt::Display for GridError {
    /// A one-line description for the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadCount(field, n) => write!(f, "{field} cannot be {n}"),
            Self::BadDistance(field, m) => write!(f, "{field} cannot be {m} m"),
            Self::Overlap {
                size,
                size_m,
                gap,
                gap_m,
                what,
            } => write!(
                f,
                "The {size} ({size_m} m) is {what} than the {gap} ({gap_m} m), so the boxes would overlap."
            ),
        }
    }
}

impl std::error::Error for GridError {}

/// The shape of the grid and of the pit boxes beside the road, without their counts.
/// Positions are measured from the start line: the grid behind it, the pits ahead.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GridShape {
    /// Columns across the grid, 1 to [`MAX_COLUMNS`]. Slots fill a row across, pole first.
    pub columns: usize,
    /// Gap between slots in the same column, metres.
    pub row_gap_m: f64,
    /// Whether the rows are staggered or side by side.
    pub row_style: RowStyle,
    /// The side of the road the pole slot is on, looking in the driving direction.
    pub pole_side: Side,
    /// Distance from the start line back to the pole slot, metres.
    pub setback_m: f64,
    /// Gap between neighbouring columns, metres.
    pub column_gap_m: f64,
    /// How far an even-numbered column drops back behind the one before it when the
    /// rows are staggered, metres: 0 up to half the row spacing (T-282).
    pub stagger_m: f64,
    /// Length of a grid slot along the road, metres.
    pub slot_length_m: f64,
    /// Width of a grid slot across the road, metres.
    pub slot_width_m: f64,
    /// Length of a pit box beside the road, along it, metres.
    pub box_length_m: f64,
    /// Width of a pit box beside the road, across it, metres.
    pub box_width_m: f64,
    /// The side of the road the pit boxes are on, when the track has no pit lane.
    pub pit_side: Side,
    /// Gap between neighbouring pit boxes, metres.
    pub pit_spacing_m: f64,
    /// How far the pit boxes sit outside the road edge, metres.
    pub pit_offset_m: f64,
    /// How far past the start line the first pit box is, metres.
    pub pit_first_m: f64,
    /// How far each grid slot is moved from its designed place (T-090), by slot number.
    #[serde(skip_serializing_if = "all_none")]
    pub slot_nudges: Nudges,
    /// How far each pit box is moved from its designed place (T-090), by box number.
    #[serde(skip_serializing_if = "all_none")]
    pub box_nudges: Nudges,
}

impl Default for GridShape {
    /// Two staggered columns, pole on the left, and boxes on the right: the grid
    /// every export used before the designer (T-073).
    fn default() -> Self {
        Self {
            columns: DEFAULT_COLUMNS,
            row_gap_m: DEFAULT_ROW_GAP_M,
            row_style: RowStyle::Staggered,
            pole_side: Side::Left,
            setback_m: DEFAULT_SETBACK_M,
            column_gap_m: DEFAULT_COLUMN_GAP_M,
            stagger_m: DEFAULT_STAGGER_M,
            slot_length_m: DEFAULT_SLOT_LENGTH_M,
            slot_width_m: DEFAULT_SLOT_WIDTH_M,
            box_length_m: DEFAULT_BOX_LENGTH_M,
            box_width_m: DEFAULT_BOX_WIDTH_M,
            pit_side: Side::Right,
            pit_spacing_m: DEFAULT_PIT_SPACING_M,
            pit_offset_m: DEFAULT_PIT_OFFSET_M,
            pit_first_m: DEFAULT_PIT_FIRST_M,
            slot_nudges: NO_NUDGES,
            box_nudges: NO_NUDGES,
        }
    }
}

/// `value` when it is a number from `min` to `max`, else the error naming `field`.
pub(super) fn in_range(
    field: &'static str,
    value: f64,
    min: f64,
    max: f64,
) -> Result<(), GridError> {
    // NaN fails the range test too.
    if (min..=max).contains(&value) {
        Ok(())
    } else {
        Err(GridError::BadDistance(field, value))
    }
}

impl GridShape {
    /// Checks every value against its limits.
    ///
    /// # Errors
    /// The first [`GridError`] found.
    pub fn check(&self) -> Result<(), GridError> {
        if !(MIN_COLUMNS..=MAX_COLUMNS).contains(&self.columns) {
            return Err(GridError::BadCount("columns", self.columns));
        }
        in_range("rowGapM", self.row_gap_m, MIN_ROW_GAP_M, MAX_ROW_GAP_M)?;
        in_range(
            "staggerM",
            self.stagger_m,
            MIN_STAGGER_M,
            MAX_ROW_GAP_M * MAX_STAGGER_SHARE,
        )?;
        in_range(
            "columnGapM",
            self.column_gap_m,
            MIN_COLUMN_GAP_M,
            MAX_COLUMN_GAP_M,
        )?;
        in_range("setbackM", self.setback_m, MIN_SETBACK_M, MAX_SETBACK_M)?;
        in_range(
            "pitSpacingM",
            self.pit_spacing_m,
            MIN_PIT_SPACING_M,
            MAX_PIT_SPACING_M,
        )?;
        in_range(
            "pitOffsetM",
            self.pit_offset_m,
            MIN_PIT_OFFSET_M,
            MAX_PIT_OFFSET_M,
        )?;
        in_range(
            "pitFirstM",
            self.pit_first_m,
            MIN_PIT_FIRST_M,
            MAX_PIT_FIRST_M,
        )?;
        self.check_sizes()?;
        self.slot_nudges
            .iter()
            .chain(&self.box_nudges)
            .try_for_each(Nudge::check)
    }
}

/// The grid and pit boxes a track asks for: how many of each, and their shape. Export
/// places as many as the start straight holds, up to these counts.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GridDesign {
    /// Grid slots asked for, 1 to [`MAX_SLOTS`].
    pub slots: usize,
    /// Pit boxes beside the road asked for, 1 to [`MAX_SLOTS`]. A pit lane has its own.
    pub boxes: usize,
    /// Where the slots and boxes go.
    #[serde(flatten)]
    pub shape: GridShape,
}

impl Default for GridDesign {
    /// Twelve slots and twelve boxes in the default shape.
    fn default() -> Self {
        Self {
            slots: DEFAULT_GRID_SLOTS,
            boxes: DEFAULT_PIT_BOXES,
            shape: GridShape::default(),
        }
    }
}

impl GridDesign {
    /// Checks the counts and the shape against their limits.
    ///
    /// # Errors
    /// The first [`GridError`] found.
    pub fn check(&self) -> Result<(), GridError> {
        for (field, count) in [("slots", self.slots), ("boxes", self.boxes)] {
            if !(MIN_SLOTS..=MAX_SLOTS).contains(&count) {
                return Err(GridError::BadCount(field, count));
            }
        }
        self.shape.check()
    }
}

#[cfg(test)]
mod tests;
