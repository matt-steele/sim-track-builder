//! Assembling a track's `.kn5`: ground meshes, materials, and the dummies AC
//! reads for the grid, pits, hotlap start and timing gates.

mod build;
mod fit;
mod markers;
mod material;
mod pit;
mod straight;
mod surface;
mod validate;

pub use build::{
    DEFAULT_GRID_SLOTS, DEFAULT_PIT_BOXES, MAX_ROAD_COLUMN_M, ROAD_STRIPS, SceneAssets, SceneError,
    SceneSpec, build_scene, road_strips,
};
pub use fit::{
    MIN_GRASS_M, fit_grass_width, fit_markers, fit_markers_at, start_on_straight, starting_at,
    straightest_start,
};
pub use markers::{
    MAX_SLOTS, MarkerLayout, grid_slot_offset, is_marker, marker_extent, marker_mesh,
    place_markers, place_markers_with_pits,
};
pub use pit::PitScene;
pub use straight::{SMALLEST_MARKERS, StraightFit, fit_on_straight};
pub use surface::Surface;
