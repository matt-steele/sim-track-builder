//! Manifest parts for what is drawn and collided with: surfaces, materials, meshes, LODs
//! and instances.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::LocalPos;

/// The material classes the runtime knows (STBG-FR-9); every material and surface names one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)] // The names are the documentation; FORMAT.md lists them.
pub enum MaterialClass {
    Asphalt,
    Concrete,
    KerbPaint,
    LinePaint,
    Grass,
    GrassBlade,
    Gravel,
    Sand,
    Dirt,
    Rock,
    Terrain,
    Barrier,
    Fence,
    Foliage,
    Bark,
    Building,
    Glass,
    Metal,
    Decal,
    Generic,
}

impl MaterialClass {
    /// Every class, in the order FORMAT.md lists them.
    pub const ALL: [Self; 20] = [
        Self::Asphalt,
        Self::Concrete,
        Self::KerbPaint,
        Self::LinePaint,
        Self::Grass,
        Self::GrassBlade,
        Self::Gravel,
        Self::Sand,
        Self::Dirt,
        Self::Rock,
        Self::Terrain,
        Self::Barrier,
        Self::Fence,
        Self::Foliage,
        Self::Bark,
        Self::Building,
        Self::Glass,
        Self::Metal,
        Self::Decal,
        Self::Generic,
    ];
}

/// A material's texture slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MapSlot {
    /// Base colour.
    Albedo,
    /// Tangent-space normal map.
    Normal,
    /// Occlusion, roughness, metallic in R, G, B.
    Orm,
    /// Emitted light.
    Emission,
    /// Alpha mask.
    Opacity,
    /// Tiling detail colour.
    DetailAlbedo,
    /// Tiling detail normal.
    DetailNormal,
}

impl MapSlot {
    /// The slot's name as the manifest writes it.
    #[must_use]
    pub fn name(self) -> &'static str {
        // Same spelling as the serde names (snake_case).
        match self {
            Self::Albedo => "albedo",
            Self::Normal => "normal",
            Self::Orm => "orm",
            Self::Emission => "emission",
            Self::Opacity => "opacity",
            Self::DetailAlbedo => "detail_albedo",
            Self::DetailNormal => "detail_normal",
        }
    }
}

/// A material parameter: one number or a 3- or 4-number colour.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Param {
    /// A plain number.
    Number(f64),
    /// An RGB or RGBA colour.
    Color(Vec<f64>),
}

/// A physics surface.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Surface {
    /// Surface id, named by collision meshes.
    pub id: String,
    /// What it is made of.
    pub class: MaterialClass,
    /// Grip relative to clean asphalt.
    pub friction: f64,
    /// Extra rolling resistance.
    pub rolling_resistance: f64,
    /// Counts as track for track limits.
    pub is_valid_track: bool,
}

/// A material as intent: class, maps and parameters, no shader code (STBG-FR-9).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Material {
    /// Material id, named by meshes.
    pub id: String,
    /// The class whose shader the runtime uses.
    pub class: MaterialClass,
    /// Texture path per slot.
    pub maps: BTreeMap<MapSlot, String>,
    /// Shader parameters by name.
    pub params: BTreeMap<String, Param>,
}

/// What a mesh is, for culling, shadows and gameplay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)] // The names are the documentation; FORMAT.md lists them.
pub enum MeshRole {
    Road,
    Kerb,
    Verge,
    Runoff,
    Terrain,
    Barrier,
    Fence,
    Wall,
    Building,
    Prop,
    Vegetation,
    Decal,
    Pit,
    CollisionOnly,
}

/// One glTF file and where it sits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mesh {
    /// Mesh id.
    pub id: String,
    /// `meshes/<name>.glb`.
    pub file: String,
    /// The chunk its geometry is relative to.
    pub chunk: String,
    /// Chunk-local offset of the mesh's own origin.
    pub offset: LocalPos,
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

/// Switch distances for a set of LOD meshes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LodGroup {
    /// Group id, named by meshes.
    pub id: String,
    /// Distance at which each level after the first takes over, ascending.
    pub distances_m: Vec<f64>,
}

/// One species' instances in one chunk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstanceSet {
    /// Set id.
    pub id: String,
    /// Library species id.
    pub species: String,
    /// `instances/<name>.bin`.
    pub file: String,
    /// The chunk its transforms are relative to.
    pub chunk: String,
    /// Number of transforms in the file.
    pub count: u32,
    /// Mesh ids drawn for it, best first.
    pub mesh_lods: Vec<String>,
    /// Impostor atlas, when the species has one.
    pub impostor: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_slot_name_matches_the_serde_name() {
        for slot in [
            MapSlot::Albedo,
            MapSlot::Normal,
            MapSlot::Orm,
            MapSlot::Emission,
            MapSlot::Opacity,
            MapSlot::DetailAlbedo,
            MapSlot::DetailNormal,
        ] {
            assert_eq!(serde_json::to_value(slot).expect("serialises"), slot.name());
        }
    }
}
