//! Track layouts built from elements: straights, corners and chicanes joined end
//! to end, as in the top-down editor (TRK-1 to TRK-5, TRK-12, VIZ-12).
//!
//! A port of the web app's `src/core/geometry` arc integrator. Each element's
//! curvature profile is integrated into a fine table of poses; tables are joined,
//! width steps at joins are faded, and the result is resampled evenly. Closed
//! layouts become a [`Centreline`](crate::track::Centreline) for export.
//!
//! The plan view uses x east and y north with headings counter-clockwise from
//! east, as the web app does. World space maps north to -Z (see [`to_world`]).

mod blend;
mod build;
mod check;
mod defaults;
mod file;
mod limits;
mod shapes;
mod spec;
mod table;

pub use build::{LOOP_DISTANCE_M, LOOP_HEADING_DEG, MAX_ELEMENTS};
pub use build::{Layout, LayoutError, LayoutSample, build_layout, to_world};
pub use check::MAX_LAYOUT_LENGTH_M;
pub use defaults::{
    DEFAULT_RESTRICTION, DEFAULT_TIGHTNESS, default_corner_radius, default_length_m,
};
pub use file::{FileError, MAX_FILE_BYTES, parse_track_file};
pub use limits::{effective_length_m, length_range_m, minimum_length_m};
pub use shapes::{MAX_TURN_DEG, MAX_WIDTH_CHANGE};
pub use spec::{
    ApexType, ChicaneDirection, ChicaneSpec, CornerSpec, ElementSpec, Pose, StraightSpec,
    TrackSpec, TurnDirection,
};
pub use table::{MAX_WIDTH_M, MIN_WIDTH_M, clamp_width, exit_width_m};
