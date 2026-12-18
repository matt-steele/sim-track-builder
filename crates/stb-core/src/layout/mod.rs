//! Track layouts built from elements: straights and corners joined end
//! to end, as in the top-down editor (TRK-1 to TRK-5, TRK-12, VIZ-12).
//!
//! A port of the web app's `src/core/geometry` arc integrator. Each element's
//! curvature profile is integrated into a fine table of poses; tables are joined,
//! width steps at joins are faded, and the result is resampled evenly. Closed
//! layouts become a [`Centreline`](crate::track::Centreline) for export.
//!
//! The plan view uses x east and y north with headings counter-clockwise from
//! east, as the web app does. World space maps north to -Z (see [`to_world`]).

mod autoclose;
mod blend;
mod build;
mod check;
mod close_path;
mod defaults;
mod features;
mod file;
mod fit;
mod legacy;
mod limits;
mod lookup;
pub(crate) mod nearest;
mod open_road;
mod place;
mod shapes;
mod spec;
mod station;
mod table;
mod trace;

pub use autoclose::{CLOSING_TIGHTNESS, closing_elements};
pub use build::{
    EXPORT_STEP_M, LOOP_DISTANCE_M, LOOP_HEADING_DEG, Layout, LayoutError, LayoutSample,
    MAX_ELEMENTS, build_layout, to_world,
};
pub use check::MAX_LAYOUT_LENGTH_M;
pub use close_path::{
    ClosingPath, CornerStyle, MIN_CLOSING_TURN_DEG, closing_paths, relative_pose,
};
pub use defaults::{
    DEFAULT_TIGHTNESS, MAX_CORNER_RADIUS_M, MIN_ELEMENT_LENGTH_M, MIN_INSIDE_EDGE_RADIUS_M,
    MIN_STRAIGHT_LENGTH_M, corner_radius_range, default_corner_radius, default_length_m,
    tightness_for_radius,
};
pub use features::CornerFeature;
pub use file::{FileError, MAX_FILE_BYTES, parse_track_file};
pub use fit::{PlanPoint, PointPair, RigidMotion, best_fit};
pub use legacy::{ChicanePart, ChicaneRemap, migrate_chicanes};
pub use limits::{STRAIGHT_RANGE_MAX_M, effective_length_m, length_range_m, minimum_length_m};
pub use lookup::offset_point;
pub use place::{LoopGap, exit_width_m, rotate_pose, start_before, start_for_rotation};
pub use shapes::{MAX_TURN_DEG, MAX_WIDTH_CHANGE, clamp_change, smootherstep};
pub use spec::{ApexType, CornerSpec, ElementSpec, Pose, StraightSpec, TrackSpec, TurnDirection};
pub use station::{Station, station_at, station_s};
pub use table::{MAX_WIDTH_M, MIN_WIDTH_M, clamp_width};
pub use trace::{
    MAX_TRACE_POINTS, MIN_CLICK_SPACING_M, MIN_TRACE_POINTS, TraceError, TraceFit, fit_trace,
};
