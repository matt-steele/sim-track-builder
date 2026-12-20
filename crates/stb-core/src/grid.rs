//! The grid and pit box designer (T-023, SURF-4): how many grid slots and pit boxes a
//! track asks for, and where they go. The user sets the grid's columns, row gap,
//! stagger, pole side and setback, and the side, spacing, gap from the road and start of
//! the pit boxes beside the road. The defaults give the grid every export used before.
//!
//! This module holds the saved description, its limits and the placing maths; the
//! scene builds the `AC_START_n` and `AC_PIT_n` dummies from it, and the editor's
//! edits are in `editor::grid`.

mod design;
mod nudge;
mod place;
mod sizes;

pub use design::{
    DEFAULT_COLUMN_GAP_M, DEFAULT_COLUMNS, DEFAULT_GRID_SLOTS, DEFAULT_PIT_BOXES,
    DEFAULT_PIT_FIRST_M, DEFAULT_PIT_OFFSET_M, DEFAULT_PIT_SPACING_M, DEFAULT_ROW_GAP_M,
    DEFAULT_SETBACK_M, DEFAULT_STAGGER_M, GridDesign, GridError, GridShape, MAX_COLUMN_GAP_M,
    MAX_COLUMNS, MAX_PIT_FIRST_M, MAX_PIT_OFFSET_M, MAX_PIT_SPACING_M, MAX_ROW_GAP_M,
    MAX_SETBACK_M, MAX_SLOTS, MAX_STAGGER_SHARE, MIN_COLUMN_GAP_M, MIN_COLUMNS, MIN_PIT_FIRST_M,
    MIN_PIT_OFFSET_M, MIN_PIT_SPACING_M, MIN_ROW_GAP_M, MIN_SETBACK_M, MIN_SLOTS, MIN_STAGGER_M,
    RowStyle,
};
pub use nudge::{MAX_NUDGE_ALONG_M, MAX_NUDGE_LATERAL_M, MarkerKind, Nudge};
pub use sizes::{
    DEFAULT_BOX_LENGTH_M, DEFAULT_BOX_WIDTH_M, DEFAULT_SLOT_LENGTH_M, DEFAULT_SLOT_WIDTH_M,
    MAX_BOX_LENGTH_M, MAX_BOX_WIDTH_M, MAX_SLOT_LENGTH_M, MAX_SLOT_WIDTH_M, MIN_BOX_LENGTH_M,
    MIN_BOX_WIDTH_M, MIN_SLOT_LENGTH_M, MIN_SLOT_WIDTH_M,
};
