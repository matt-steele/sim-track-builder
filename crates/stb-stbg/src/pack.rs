//! The packager's engine-free core (STBG-22): turns a [`Handoff`] and its world transforms
//! into the package's manifest and instance buffers. Chunks are chosen here, geometry is
//! rebased from f64 world space to float32 chunk-local space here (STBG-3), and nothing
//! touches the disk: [`crate::pack_io`] reads the handoff folder and writes the result.

mod bounds;
mod build;

pub use bounds::Aabb;
pub use build::{Plan, plan};
