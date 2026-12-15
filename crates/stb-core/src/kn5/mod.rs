//! Reading and writing Assetto Corsa `.kn5` model files (version 6).
//!
//! A `.kn5` holds a track's textures, materials and a node tree of transforms
//! and meshes. The layout, confirmed against the Mugello reference track, is
//! documented in `notes/ac1-format-notes.md` in the project files:
//!
//! 1. Header: `"sc6969"`, `i32` version, and for version > 5 one extra `i32`.
//! 2. Textures: count, then type, name, byte size and the raw (DDS) bytes.
//! 3. Materials: name, shader, blend mode, alpha test, depth mode, properties and samplers.
//! 4. The node tree, depth first from one root.
//!
//! All values are little-endian; strings are an `i32` length and the bytes.
//! Positions are metres with Y up.

mod binary;
mod model;
mod read;
mod write;

#[cfg(test)]
mod tests;

pub use binary::Kn5Error;
pub use model::{Kn5, Material, MaterialProperty, Mesh, Node, NodeKind, Sampler, Texture, Vertex};
pub use read::read_kn5;
pub use write::write_kn5;

/// The magic bytes every `.kn5` starts with.
pub const MAGIC: &[u8; 6] = b"sc6969";

/// The file version this crate writes. Mugello and current AC tracks use 6.
pub const VERSION: i32 = 6;

/// Most vertices one mesh can hold, because indices are `u16`.
pub const MAX_MESH_VERTICES: usize = u16::MAX as usize;
