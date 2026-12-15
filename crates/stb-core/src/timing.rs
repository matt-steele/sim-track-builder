//! Timing lines (T-024, SURF-5): the start/finish line and up to two sector lines.
//!
//! AC times a lap with the `AC_TIME_n_L` and `AC_TIME_n_R` gates: gate 0 is the
//! start/finish line and it reads at most two more, the sector lines, so a lap has
//! one, two or three sectors. The start/finish line comes from the start line the
//! export already places; this module is about the sector lines.
//!
//! A sector line is anchored to the layout by a [`Station`](crate::layout::Station),
//! so it follows layout edits like kerbs and walls. A track that has never placed
//! one uses [`AUTOMATIC_SECTOR_FRACTIONS`] (a third and two thirds of the lap), which
//! is how every export was timed before sector lines could be placed.
//! [`sector_distances`] turns the lines' places on the lap into checked gate
//! distances for the scene.

mod gates;
mod model;

pub use gates::{
    AUTOMATIC_SECTOR_FRACTIONS, MIN_GATE_GAP_M, TimingError, lap_fraction, sector_distances,
};
pub use model::{MAX_SECTOR_LINES, SECTOR_ID_PREFIX, SectorLine, check_sector_lines};
