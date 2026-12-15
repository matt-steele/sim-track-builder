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
pub mod probe;
mod read;
mod validate;
mod write;

#[cfg(test)]
mod tests;

pub use binary::Kn5Error;
pub use model::{
    IDENTITY, Kn5, Material, MaterialProperty, Mesh, Node, NodeKind, Sampler, Texture, Vertex,
};
pub use read::read_kn5;
pub use write::write_kn5;

/// The magic bytes every `.kn5` starts with.
pub const MAGIC: &[u8; 6] = b"sc6969";

/// The file version this crate writes by default. Mugello and current AC tracks use 6.
pub const VERSION: i32 = 6;

/// Node type id of a transform (dummy) in the file.
pub(crate) const NODE_DUMMY: i32 = 1;
/// Node type id of a static mesh. Type 3, a skinned mesh, is not supported.
pub(crate) const NODE_MESH: i32 = 2;

/// Oldest file version the reader accepts.
pub const MIN_VERSION: i32 = 5;

/// Most vertices one mesh may hold. `u16` indices could address 65,536, but we
/// stay one lower, matching the 65,535 limit AC modding tools enforce, so index
/// `0xFFFF` is never used.
pub const MAX_MESH_VERTICES: usize = u16::MAX as usize;

/// Deepest node nesting the reader and writer accept. Real tracks nest a handful
/// of levels; the cap stops a corrupt file from exhausting the stack.
pub const MAX_NODE_DEPTH: usize = 64;

/// Bytes per vertex in a static mesh: position, normal, uv and tangent as `f32`.
pub(crate) const VERTEX_BYTES: usize = (3 + 3 + 2 + 3) * 4;

/// Smallest possible encoded sizes, used to reject counts a file cannot hold.
pub(crate) mod min_bytes {
    /// Texture: type, empty name, zero byte size.
    pub const TEXTURE: usize = 4 + 4 + 4;
    /// Material: two empty strings, two flag bytes, depth mode, two zero counts.
    pub const MATERIAL: usize = 4 + 4 + 1 + 1 + 4 + 4 + 4;
    /// Property: empty name, scalar and the 9 vector floats.
    pub const PROPERTY: usize = 4 + 4 + 9 * 4;
    /// Sampler: two empty strings and a slot.
    pub const SAMPLER: usize = 4 + 4 + 4;
    /// Node: type, empty name, child count, active flag.
    pub const NODE: usize = 4 + 4 + 4 + 1;
    /// One `u16` index.
    pub const INDEX: usize = 2;
    /// One byte of a string or texture blob.
    pub const BYTE: usize = 1;
}
