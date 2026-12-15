//! Pit lanes (tracker T-039): a body made of ordinary elements beside the main
//! track, an entry and an exit that blend it into the track on either side, the
//! pit boxes and the speed limit zone.
//!
//! This module holds the description the user edits and its checks. Building
//! the pit lane's shape, and exporting its surface, `AC_PIT_n` boxes and
//! `ai/pit_lane.ai`, come in later steps of the pit lane work.

mod check;
mod defaults;
mod spec;

pub use check::{
    ALONG_RANGE, BLEND_OFFSET_RANGE_M, BOX_SPACING_RANGE_M, FIRST_BOX_RANGE_M, FRACTION_RANGE,
    GAP_RANGE_M, HEADING_RANGE_DEG, LIMITER_RANGE_M, MAX_PIT_ELEMENTS, MIN_BOXES, PitError,
    SPEED_RANGE_KMH, TAPER_RANGE_M,
};
pub use defaults::{
    DEFAULT_BOX_SPACING_M, DEFAULT_FIRST_BOX_M, DEFAULT_GAP_M, DEFAULT_LIMITER_END_M,
    DEFAULT_LIMITER_START_M, DEFAULT_PIT_WIDTH_M, DEFAULT_SPEED_KMH, DEFAULT_TAPER_M,
    FIRST_PIT_ELEMENT_ID, inside_side,
};
pub use spec::{
    BlendPoint, BodyAnchor, Limiter, Merge, PitBoxes, PitElement, PitEnd, PitLaneSpec, Side,
    TrackPoint,
};
