//! Mesh generation from a [`crate::track::Centreline`].
//!
//! Meshes come out as ready-to-write [`crate::kn5::Mesh`] values, split into
//! chunks that respect the 65,535-vertex limit.

mod ribbon;

pub(crate) use ribbon::make_mesh as ground_mesh;
pub use ribbon::{
    RibbonError, RibbonSpec, bounding_sphere, min_vertex_limit, open_ribbon_meshes, ribbon_meshes,
};
