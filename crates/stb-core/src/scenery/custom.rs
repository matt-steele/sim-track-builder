//! Custom meshes the person loads themselves (T-275): the engine-free model of a mesh in
//! the editor's own units, and the [`MeshLoader`] interface a file format implements to
//! produce it. The one loader so far reads FBX ([`FbxLoader`]); another format means
//! another loader, with nothing else changing.
//!
//! A loaded mesh is always in metres, right-handed, with +Y up, as the rest of the
//! editor's world (x east, z south), whatever units and axes the source file used. What
//! the checks found is in the [`ImportReport`] so the editor can show it before the mesh
//! is placed.

mod fbx;
mod loader;
mod mesh;

pub use fbx::FbxLoader;
pub use loader::{ImportReport, Imported, LoadError, MeshLoader, SiblingFiles, loader_for};
pub use mesh::{
    Bounds, CustomImage, CustomMaterial, CustomMesh, MAX_IMAGE_COUNT, MAX_MESH_EXTENT_M,
    MAX_MESH_FILE_BYTES, MAX_MESH_TRIANGLES, MIN_MESH_EXTENT_M, MeshPart,
};
