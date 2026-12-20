//! Manifest parts for lighting and the ground: sky, fog, terrain and grass maps.

use serde::{Deserialize, Serialize};

use super::{Foliage, Ground, MaterialClass, PostLook, Water};

/// Lighting and look (STBG-FR-18). Time of day is dynamic (STBG-3 item 1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lighting {
    /// Always `dynamic`.
    pub time_of_day: String,
    /// Default session start, hours from midnight.
    pub start_time_h: f64,
    /// Latitude for the sun path.
    pub latitude_deg: f64,
    /// The sky.
    pub sky: Sky,
    /// Distance fog.
    pub fog: Fog,
    /// Exposure compensation.
    pub exposure_ev: f64,
    /// Global illumination method.
    pub gi_mode: GiMode,
    /// Post-processing and light strength, when the package sets them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post: Option<PostLook>,
    /// Open water (a coast or lagoon), when the package has some.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub water: Option<Water>,
    /// Ground-shader overrides (tint, horizon colour, strata), when the package sets them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ground: Option<Ground>,
    /// Leaf-card shader overrides (tint, translucency), when the package sets them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foliage: Option<Foliage>,
}

/// How the sky is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkyKind {
    /// Computed from the sun.
    Procedural,
    /// An HDR panorama.
    Hdri,
}

/// The sky.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sky {
    /// Procedural or HDRI.
    pub kind: SkyKind,
    /// The panorama's path, for `hdri`.
    pub hdri: Option<String>,
}

/// Distance fog.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fog {
    /// Density, 0 for none.
    pub density: f64,
    /// Linear RGB.
    pub color: [f64; 3],
}

/// Global illumination method.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)] // The names are the documentation; FORMAT.md lists them.
pub enum GiMode {
    None,
    Sdfgi,
    Voxelgi,
}

/// Heightfield terrain (STBG-FR-11).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Terrain {
    /// World X and Z of sample (0, 0), f64.
    pub origin: [f64; 2],
    /// Metres between samples.
    pub cell_size_m: f64,
    /// Columns and rows.
    pub size: [u32; 2],
    /// 32-bit float EXR of world heights.
    pub height: String,
    /// Material classes by slot, at most [`crate::MAX_TERRAIN_MATERIALS`].
    pub materials: Vec<MaterialClass>,
    /// RGBA8 PNG: base slot, overlay slot, blend.
    pub material_map: String,
    /// RGB8 colour map.
    pub color_map: Option<String>,
    /// 8-bit hole map.
    pub hole_map: Option<String>,
}

/// Vegetation maps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vegetation {
    /// Grass maps on the terrain grid.
    pub grass: Option<Grass>,
}

/// Grass density, height and colour maps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grass {
    /// Density, 0 to 1.
    pub density_map: String,
    /// Blade height scale.
    pub height_map: String,
    /// Tint.
    pub color_map: String,
}
