//! Kerbs (T-020, SURF-1): raised or flat strips along the road's edges, placed by
//! stretch and side with a width, a height and a cross profile.
//!
//! A kerb lies just off the road: its inner edge is the road edge and it extends
//! outward by its width, so the road keeps its full width. Both its edges sit flush
//! with the ground, and between them the profile raises it by up to its height. The
//! drivable areas, the grass and the land start at the kerb's outer edge instead of
//! the road edge ([`KerbBands::width_at`] says how far out that is), so nothing
//! overlaps it. Each end tapers to nothing over [`TAPER_M`], so that edge moves out
//! and back smoothly with no gap.
//!
//! Kerbs are anchored to the layout by [`Station`](crate::layout::Station)s, so they
//! follow layout edits. [`default_kerbs`] places one on the inside of every apex and
//! one on the outside of every corner exit; [`KerbBands`] resolves them onto the lap
//! for the export's meshes.

mod bands;
mod colours;
mod look;
mod model;
mod place;
mod ribs;

pub use bands::{KerbBands, KerbCross, KerbError, KerbSpan};
pub use colours::{
    DEFAULT_BAND_M, KERB_RED, KERB_WHITE, KerbColours, MAX_BAND_M, MAX_COLOURS, MAX_SCHEMES,
    MIN_BAND_M, MIN_COLOURS, schemes_of,
};
pub use look::{HUMP_SAMPLES, KerbLook, KerbShape, MAX_PROFILE_POINTS, ProfilePoint, check_points};
pub use model::{
    DEFAULT_HEIGHT_M, DEFAULT_PROFILE, DEFAULT_WIDTH_M, KERB_ID_PREFIX, Kerb, KerbProfile,
    MAX_HEIGHT_M, MAX_KERBS, MAX_WIDTH_M, MIN_WIDTH_M, RAMP_PEAK, TAPER_M, check_kerbs,
};
pub use place::{EXIT_RUN_M, MIN_CORNER_DEG, MIN_KERB_M, default_kerbs};
pub use ribs::{
    MAX_RIB_HEIGHT_M, MAX_RIB_SPACING_M, MAX_RIB_WIDTH_M, MIN_RIB_GAP_M, MIN_RIB_HEIGHT_M,
    MIN_RIB_SPACING_M, MIN_RIB_WIDTH_M, Ribs,
};
