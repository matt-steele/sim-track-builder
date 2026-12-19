//! A loaded mesh kept in the track (T-276): saved inside the `.stbtrack` so the track
//! opens anywhere, and shared by every item that uses it.

use std::sync::Arc;

use serde::{Deserialize, Serialize, Serializer};

use super::loader::LoadError;
use super::mesh::CustomMesh;
use super::pack::PackedMesh;

/// Most meshes one track may carry, which bounds the file's size.
pub const MAX_ASSETS: usize = 32;
/// Prefix of asset ids (`a1`, `a2`, ...).
pub const ASSET_ID_PREFIX: &str = "a";

/// A mesh with the id items refer to it by. Cloning shares the mesh, so an undo
/// snapshot costs nothing.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "SavedAsset")]
pub struct CustomAsset {
    /// Unique id within the document (`a1`, `a2`, ...).
    pub id: String,
    /// The mesh, checked.
    pub mesh: Arc<CustomMesh>,
}

/// An asset as saved: its id and its packed mesh.
#[derive(Serialize, Deserialize)]
struct SavedAsset {
    /// The asset's id.
    id: String,
    /// The mesh, packed.
    #[serde(flatten)]
    mesh: PackedMesh,
}

impl PartialEq for CustomAsset {
    /// Equal when the ids match and the meshes are the same one or hold the same numbers;
    /// the shared case is the usual one (an undo snapshot) and costs one comparison.
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && (Arc::ptr_eq(&self.mesh, &other.mesh) || self.mesh == other.mesh)
    }
}

impl TryFrom<SavedAsset> for CustomAsset {
    type Error = LoadError;

    /// Unpacks the mesh and keeps the id.
    fn try_from(saved: SavedAsset) -> Result<Self, LoadError> {
        Ok(Self {
            id: saved.id,
            mesh: Arc::new(saved.mesh.try_into()?),
        })
    }
}

impl Serialize for CustomAsset {
    /// Packs the mesh next to the id.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        SavedAsset {
            id: self.id.clone(),
            mesh: PackedMesh::from(&*self.mesh),
        }
        .serialize(serializer)
    }
}

#[cfg(test)]
mod tests;
