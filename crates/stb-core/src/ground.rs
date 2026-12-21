//! The off-track ground model (approved design `claude_log/archive/designs/ground-model.md`):
//! drivable off-track areas such as asphalt runoff and gravel traps, worked out
//! after the road so they always meet it.
//!
//! An area is a boundary curve that leaves the road edge at one place, runs out
//! through control points the user places, and comes back to the same edge further
//! along. Everything is anchored to the layout by [`Station`](crate::layout::Station)s,
//! so areas follow layout edits. Heights come from the road's elevation baseline
//! carried outward (see [`outline`]), plus each point's own offset.
//!
//! A verge band ([`plan_band`]) is an area planned for the user: an even width of one
//! surface along a stretch of edge.
//!
//! Land terrain ([`landform`]) is the natural ground beyond the road and the areas:
//! a flat plane plus the sum of every terrain point's bump and every terrain curve's
//! ridge or valley ([`terrain_curve`], shaped by [`curve_shape`]), plus generated
//! rolling relief when the track has it ([`relief`]); real ground imported from an
//! elevation file ([`imported`], on a [`height_grid`]) takes the flat plane's place.
//!
//! Calculation order: the layout, then the road's heights, then the areas' outlines,
//! then one triangulation of every area (overlaps are layers, the top one's surface
//! wins) with interior heights from a membrane solve, then the land. Each step only
//! reads the ones before it.

mod area;
mod band;
mod check;
mod clearance;
mod cluster;
mod corner_of;
mod curve;
mod curve_shape;
mod defaults;
mod draw;
mod fill;
mod footprint;
mod height_grid;
mod imported;
mod land;
mod land_blend;
mod landform;
mod membrane;
mod outline;
mod past_kerbs;
mod place;
mod pslg;
mod relief;
mod simplify;
mod snap;
mod terrain_curve;
#[cfg(test)]
pub(crate) mod test_support;

pub use area::{
    BoundaryPoint, MAX_AREAS, MAX_HEIGHT_OFFSET_M, MAX_OFFSET_M, MAX_POINTS, MIN_OFFSET_M, RoadRef,
    RunoffArea, SurfaceKind,
};
pub use band::{BAND_POINT_SPACING_M, BandPlan, DEFAULT_BAND_WIDTH_M, even_width, plan_band};
pub use check::{AreaError, MIN_POINT_GAP_M, MIN_SPAN_M, ROAD_TOLERANCE_M, check_numbers};
pub use clearance::{CLEARANCE_STEP_M, Clearance, clearance};
pub use cluster::{
    cluster_ground, cluster_outlines, clusters, ground_mesh, ground_mesh_around, snapped_outlines,
    solve_clusters,
};
pub use corner_of::corner_number;
pub use curve::{BOUNDARY_STEP_M, smooth_curve};
pub use curve_shape::{CURVE_STEP_M, CurveShape};
pub use defaults::{
    DEFAULT_EXIT_RUN_M, DEFAULT_GRAVEL_WIDTH_M, DEFAULT_LAYERS, DEFAULT_MIN_STRETCH_M,
    DEFAULT_RUNOFF_WIDTH_M, DEFAULT_WIDTH_SHARES, Stretch, default_stretches,
};
pub use draw::{MIN_CLICK_GAP_M, MIN_CURVE_CLICKS, nearest_sample, outer_edge, thin_curve};
pub use fill::{FLAT_TRIANGLE_SHAPE, interior_points, is_flat_triangle, point_in_ring};
pub use footprint::{FILL_SPACING_M, GroundError, GroundMesh, triangulate};
pub use height_grid::{
    HEIGHT_LEVELS, HeightGrid, MAX_GRID_NODES, MIN_GRID_SIDE, catmull_rom_weights, quantise,
};
pub use imported::{
    IMPORT_MARGIN_M, ImportedGround, ImportedGroundSave, MAX_SHIFT_M, MAX_SOURCE_CHARS,
};
pub use land::{
    HoleIndex, LAND_BLEND_M, LAND_GAP_FILL_M, LAND_MARGIN_M, LAND_MAX_BLEND_M, LAND_MAX_SLOPE,
    LAND_SHOULDER_M, LAND_SKIRT_DROP_M, LAND_SKIRT_M, LAND_SPACING_M, LandError, LandSources,
    LandSpec, MAX_LAND_NODES, NearestSeam, SeamIndex, ShapeLookup, build_land, build_land_shaped,
    conform, open_road_rings, open_road_seams,
};
pub use land_blend::{
    LandBlend, MAX_FALLOFF_WIDTH_M, MAX_GAP_FILL_M, MAX_MAX_SLOPE, MIN_FALLOFF_WIDTH_M,
    MIN_MAX_SLOPE,
};
pub use landform::{
    DEFAULT_BASE_HEIGHT_M, DEFAULT_RADIUS_M, Landform, LandformError, MAX_COORDINATE_M,
    MAX_RADIUS_M, MAX_TERRAIN_HEIGHT_M, MAX_TERRAIN_POINTS, MIN_RADIUS_M, POINTED_RADIUS_M,
    TERRAIN_ID_PREFIX, TerrainPoint, check_points, falloff,
};
pub use membrane::{MAX_ITERATIONS, SOLVER_TOLERANCE, solve_heights};
pub use outline::{AreaOutline, GroundVertex, outline, outlines};
pub use place::{
    EdgePlace, LOCATE_WINDOW_M, PointInfo, edge_height, knots, locate, locate_past_kerbs,
    locate_side, point_info,
};
pub use relief::{
    DEFAULT_FEATURE_M, DEFAULT_RELIEF_HEIGHT_M, DEFAULT_ROUGHNESS, DEFAULT_SEED, MAX_FEATURE_M,
    MAX_OCTAVES, MAX_RELIEF_HEIGHT_M, MAX_RELIEF_STEEPNESS, MAX_ROUGHNESS, MAX_SEED, MIN_DETAIL_M,
    MIN_FEATURE_M, MIN_RELIEF_HEIGHT_M, MIN_ROUGHNESS, NOISE_PEAK, Relief, corner_gradient,
    corner_hash, fade, gradient_noise,
};
pub use simplify::{SIMPLIFY_FLAT_M, SIMPLIFY_MIN_POINTS, SIMPLIFY_TOLERANCE_M, max_deviation_m};
pub use terrain_curve::{
    CURVE_ID_PREFIX, CurvePoint, DEFAULT_CURVE_FALLOFF_M, DEFAULT_TOP_WIDTH_M, MAX_CURVE_FALLOFF_M,
    MAX_CURVE_POINTS, MAX_TERRAIN_CURVES, MAX_TOP_WIDTH_M, MIN_CURVE_FALLOFF_M,
    MIN_CURVE_POINT_GAP_M, TerrainCurve, TerrainCurveError, check_curves,
};
