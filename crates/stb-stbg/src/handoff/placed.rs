//! Handoff parts for geometry that still has to be placed on the chunk grid.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::manifest::{LocalPos, MeshRole, WorldPos};

/// One glTF file in its own object space, with where that space sits in the world.
///
/// The packager only translates it: Blender applies any rotation and scale to the vertices
/// before writing, so `position` is the whole placement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlacedMesh {
    /// Mesh id.
    pub id: String,
    /// `meshes/<name>.glb`, vertices in object space.
    pub file: String,
    /// World position (f64) of the object-space origin.
    pub position: WorldPos,
    /// Object-space minimum of the vertices (the chunk bounds are computed from it).
    pub bounds_min: LocalPos,
    /// Object-space maximum of the vertices.
    pub bounds_max: LocalPos,
    /// What it is.
    pub role: MeshRole,
    /// Drawn.
    pub render: bool,
    /// Collided with.
    pub collision: bool,
    /// Surface id when `collision` is set.
    pub surface: Option<String>,
    /// glTF material name to manifest material id.
    pub materials: BTreeMap<String, String>,
    /// LOD group, when the mesh is one level of several.
    pub lod_group: Option<String>,
    /// Level within the group, 0 the most detailed.
    pub lod: u32,
}

/// One species' instances for the whole track, in world space.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlacedInstances {
    /// Set id; the packager appends the chunk id for each chunk's set.
    pub id: String,
    /// Library species id.
    pub species: String,
    /// `placements/<name>.bin`: f64 world transforms ([`super::encode_world_transforms`]).
    pub file: String,
    /// Number of transforms in the file.
    pub count: u32,
    /// Mesh ids drawn for it, best first; the first one's bounds size each instance.
    pub mesh_lods: Vec<String>,
    /// Impostor atlas, when the species has one.
    pub impostor: Option<String>,
}
