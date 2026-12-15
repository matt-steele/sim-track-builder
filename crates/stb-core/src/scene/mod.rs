//! Assembling a track's `.kn5`: ground meshes, materials, and the dummies AC
//! reads for the grid, pits, hotlap start and timing gates.

mod build;
mod fit;
mod markers;
mod material;
mod surface;

pub use build::{SceneAssets, SceneError, SceneSpec, build_scene};
pub use fit::{
    MIN_GRASS_M, fit_grass_width, fit_markers, start_on_straight, start_within, starting_at,
};
pub use markers::{MAX_SLOTS, MarkerLayout, is_marker, marker_extent, marker_mesh, place_markers};
pub use surface::Surface;
