//! Mesh generation from a [`crate::track::Centreline`].
//!
//! Meshes come out as ready-to-write [`crate::kn5::Mesh`] values, split into
//! chunks that respect the 65,535-vertex limit.

mod atlas;
mod ribbon;
mod uv;

pub use atlas::{AtlasRun, GUTTER_M, OVERRUN_M, RoadAtlas};
pub(crate) use ribbon::make_mesh as ground_mesh;
pub use ribbon::{
    RibbonError, RibbonSpec, bounding_sphere, min_vertex_limit, open_ribbon_meshes, ribbon_meshes,
};
#[cfg(test)]
pub(crate) use uv::TEST_TILED;
pub use uv::{PlanFrame, RibbonUv, TiledUv, UvPoint};
