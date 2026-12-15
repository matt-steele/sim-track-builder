//! The off-track ground model (approved design `claude_log/designs/ground-model.md`):
//! drivable off-track areas such as asphalt runoff and gravel traps, worked out
//! after the road so they always meet it.
//!
//! An area is a boundary curve that leaves the road edge at one place, runs out
//! through control points the user places, and comes back to the same edge further
//! along. Everything is anchored to the layout by [`Station`](crate::layout::Station)s,
//! so areas follow layout edits. Heights come from the road's elevation baseline
//! carried outward (see [`outline`]), plus each point's own offset.
//!
//! Calculation order: the layout, then the road's heights, then the areas' outlines,
//! then one triangulation of every area (overlaps are layers, the top one's surface
//! wins) with interior heights from a membrane solve. Each step only reads the ones
//! before it.

mod area;
mod check;
mod clearance;
mod curve;
mod fill;
mod footprint;
mod membrane;
mod outline;
mod place;
#[cfg(test)]
pub(crate) mod test_support;

pub use area::{
    BoundaryPoint, MAX_AREAS, MAX_HEIGHT_OFFSET_M, MAX_OFFSET_M, MAX_POINTS, MIN_OFFSET_M, RoadRef,
    RunoffArea, SurfaceKind,
};
pub use check::{AreaError, MIN_POINT_GAP_M, MIN_SPAN_M, ROAD_TOLERANCE_M, check_numbers};
pub use clearance::{CLEARANCE_STEP_M, Clearance, clearance};
pub use curve::{BOUNDARY_STEP_M, catmull_rom};
pub use fill::{interior_points, point_in_ring};
pub use footprint::{FILL_SPACING_M, GroundError, GroundMesh, ground_mesh, triangulate};
pub use membrane::{MAX_ITERATIONS, SOLVER_TOLERANCE, solve_heights};
pub use outline::{AreaOutline, GroundVertex, outline, outlines};
pub use place::{
    EdgePlace, LOCATE_WINDOW_M, PointInfo, edge_height, knots, locate, locate_side, point_info,
};
