//! Kerbs (T-020, SURF-1): raised or flat strips along the road's edges, placed by
//! stretch and side with a width, a height and a cross profile.
//!
//! A kerb lies on the outermost part of the road, inside its edge: its outer edge is
//! the road edge and both its edges sit flush with the road surface, so the road, the
//! drivable areas and the land keep meeting exactly where they did. Between its edges
//! the profile raises it by up to its height. Each end tapers to nothing over
//! [`TAPER_M`], so the road beside it narrows smoothly with no gap.
//!
//! Kerbs are anchored to the layout by [`Station`](crate::layout::Station)s, so they
//! follow layout edits. [`default_kerbs`] places one on the inside of every apex and
//! one on the outside of every corner exit; [`KerbBands`] resolves them onto the lap
//! for the export's meshes.

mod bands;
mod model;
mod place;

pub use bands::{KerbBands, KerbCross, KerbError, KerbSpan};
pub use model::{
    DEFAULT_HEIGHT_M, DEFAULT_PROFILE, DEFAULT_WIDTH_M, KERB_ID_PREFIX, Kerb, KerbProfile,
    MAX_HEIGHT_M, MAX_KERBS, MAX_ROAD_SHARE, MAX_WIDTH_M, MIN_WIDTH_M, RAMP_PEAK, TAPER_M,
    check_kerbs,
};
pub use place::{EXIT_RUN_M, MIN_KERB_M, default_kerbs};
