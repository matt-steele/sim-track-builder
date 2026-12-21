//! Walls, barriers and fences along the track (T-022, SURF-3): concrete walls, tyre
//! walls, Armco and catch fences placed by stretch and side.
//!
//! A wall is anchored to the road like the off-track areas: it starts and ends at a
//! [`Station`](crate::layout::Station) on an element, sits on one side of the road
//! and keeps a set gap from that road edge, so editing other elements never moves it.
//! This module holds the saved description, its checks, where it lies on a layout
//! and its meshes; the editor's edits are in `editor::wall`.

mod detail;
mod free;
mod layers;
mod look;
mod mesh;
mod path;
mod point;
mod span;
mod spec;

pub use detail::{detail_meshes, has_detail};
pub use free::{
    FREE_WALL_ID_PREFIX, FreeWall, FreeWallError, MAX_FREE_COORD_M, MAX_FREE_POINTS,
    MAX_FREE_WALLS, MIN_FREE_POINTS, MIN_FREE_SEGMENT_M, MapPoint, check_line,
};
pub use layers::{
    CRASH_DEPTH_M, LAYER_DEPTH_M, MAX_LAYERS, STANDOFF_DEPTH_M, WallPart, split_wall,
};
pub use look::{CRASH_TILE_M, WallLook};
pub use mesh::{WALL_SINK_M, WALL_TILE_M, wall_meshes};
pub use path::{WALL_STEP_M, WallSection, wall_sections};
pub use point::{MAX_WALL_POINTS, MIN_POINT_GAP_M, OffsetCurve, WallPoint};
pub use span::{MIN_WALL_LENGTH_M, WallFit, WallSpan, on_lap, wall_fit, wall_span};
pub use spec::{
    ARMCO_POST_SPACING_M, DEFAULT_OFFSET_M, DEFAULT_TILE_M, MAX_HEIGHT_M, MAX_OFFSET_M, MAX_WALLS,
    MIN_HEIGHT_M, TYRE_TILE_M, WALL_ID_PREFIX, Wall, WallError, WallKind,
};
