//! Edge trims (TRK, road edges): subtle by-hand adjustments of where the road's left
//! and right edges lie, set by curve points along each edge. A trim sits between the
//! centreline layout and the road mesh: the centreline, its distances, the racing line
//! and the stations all stay as the elements made them, and only the width of the
//! road on one side changes (by at most [`MAX_TRIM_M`]). Each edge has its own points,
//! so the road can end up a little asymmetric about its centreline.
//!
//! A point sets how far its edge is moved out (positive) or in (negative) at a
//! station. Between points the trim follows a smooth curve that never overshoots them,
//! and it fades back to nothing over [`FADE_M`] beyond the last point of a run (so one
//! point is a local bulge, not a change to the rest of the road). The saved description
//! and checks are here; the profile along a layout is in [`profile`], applying it to a
//! layout in [`apply`], and the editor's edits in `editor::trim`.

mod apply;
mod profile;
mod spec;

pub use apply::apply_edge_trims;
pub use profile::TrimProfile;
pub use spec::{
    EdgeTrim, FADE_M, MAX_EDGE_TRIMS, MAX_TRIM_M, MIN_TRIM_GAP_M, TrimError, check_trims,
};
