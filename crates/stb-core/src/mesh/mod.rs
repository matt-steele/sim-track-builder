//! Mesh generation from a [`crate::track::Centreline`].
//!
//! Meshes come out as ready-to-write [`crate::kn5::Mesh`] values, split into
//! chunks that respect the 65,535-vertex limit.

mod ribbon;

pub use ribbon::{RibbonError, RibbonSpec, ribbon_meshes};
