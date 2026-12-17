//! The multilayer and `NMDetail` materials of the road, the land and the drivable
//! areas (T-165), built as Mugello builds its own: `ksMultilayer_fresnel_nm` for
//! road and grass (macro colour times a masked detail, with a detail normal map),
//! `ksPerPixelMultiMap_NMDetail` for runoff, gravel and sand.
//!
//! Sampler names and slots copy Mugello's materials, measured from its `.kn5`.

use super::MaterialLook;
use super::layers::LayerNames;
use crate::kn5::{Material, MaterialProperty, Sampler};
use crate::scene::build::{DEFAULT_GRASS_TILE_M, DEFAULT_UV_ALONG_M, SceneSpec};
use crate::scene::layout::{grass_normal_mult, road_normal_mult};

/// AC's multilayer shader with fresnel highlights and a detail normal map.
pub const MULTILAYER_SHADER: &str = "ksMultilayer_fresnel_nm";
/// AC's per-pixel shader with maps, a detail texture and a detail normal map.
pub const NM_DETAIL_SHADER: &str = "ksPerPixelMultiMap_NMDetail";
/// The multilayer samplers in slot order: macro colour, mask, four detail layers.
const MULTILAYER_SAMPLERS: [&str; 6] = [
    "txDiffuse",
    "txMask",
    "txDetailR",
    "txDetailG",
    "txDetailB",
    "txDetailA",
];
/// The multilayer detail normal map's sampler, and its slot (Mugello's road uses 21).
const DETAIL_NM: (&str, i32) = ("txDetailNM", 21);
/// The `NMDetail` samplers in slot order.
const NM_DETAIL_SAMPLERS: [&str; 5] = [
    "txDiffuse",
    "txNormal",
    "txMaps",
    "txDetail",
    "txNormalDetail",
];
/// Metres per repeat of the areas' grain detail.
pub const AREA_GRAIN_TILE_M: f64 = 0.5;
/// How strongly the grain's normal map bends the areas' surface (`detailNormalBlend`).
const AREA_DETAIL_NORMAL_BLEND: f32 = 1.0;

/// The fresnel highlight of a `ksMultilayer_fresnel_nm` material.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FresnelLook {
    /// `fresnelC`: strength facing the camera.
    pub c: f32,
    /// `fresnelEXP`: how fast it grows towards grazing angles.
    pub exp: f32,
    /// `fresnelMaxLevel`: its cap (0 turns it off).
    pub max_level: f32,
    /// `tarmacSpecularMultiplier`: strength of the grazing term.
    pub tarmac: f32,
}

/// The road's highlight: about `ksSpecular` 0.1 facing the camera, rising to a
/// damp-looking sheen at grazing angles.
pub const ROAD_FRESNEL: FresnelLook = FresnelLook {
    c: 0.1,
    exp: 4.0,
    max_level: 0.25,
    tarmac: 0.3,
};
/// Grass has no highlight.
pub const GRASS_FRESNEL: FresnelLook = FresnelLook {
    c: 0.0,
    exp: 1.0,
    max_level: 0.0,
    tarmac: 0.0,
};

/// Metres per repeat of the road's and the grass's detail textures.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DetailTiles {
    /// The road's asphalt detail.
    pub road_m: f64,
    /// The grass detail.
    pub grass_m: f64,
}

impl Default for DetailTiles {
    /// The scene defaults, which the 3D preview also uses.
    fn default() -> Self {
        Self {
            road_m: DEFAULT_UV_ALONG_M,
            grass_m: DEFAULT_GRASS_TILE_M,
        }
    }
}

impl DetailTiles {
    /// The tiles `spec` asks for.
    #[must_use]
    pub fn of(spec: &SceneSpec) -> Self {
        Self {
            road_m: spec.uv_along_tile_m,
            grass_m: spec.grass_tile_m,
        }
    }
}

/// `look`'s lighting values, as every AC track shader reads them.
fn lighting(look: &MaterialLook) -> Vec<MaterialProperty> {
    [
        ("ksAmbient", look.ambient),
        ("ksDiffuse", look.diffuse),
        ("ksSpecular", look.specular),
        ("ksSpecularEXP", look.specular_exp),
        ("ksEmissive", 0.0),
        ("ksAlphaRef", 0.0),
    ]
    .iter()
    .map(|&(n, v)| MaterialProperty::scalar(n, v))
    .collect()
}

/// Samplers from (name, texture) pairs, in slot order from 0.
fn samplers<'a>(pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> Vec<Sampler> {
    pairs
        .into_iter()
        .zip(0..)
        .map(|((name, texture), slot)| Sampler {
            name: name.into(),
            slot,
            texture: texture.into(),
        })
        .collect()
}

/// An opaque material named after `look`.
fn opaque(look: &MaterialLook, shader: &str) -> Material {
    Material {
        name: look.name.to_owned(),
        shader: shader.to_owned(),
        blend_mode: 0,
        alpha_tested: false,
        depth_mode: 0,
        properties: lighting(look),
        samplers: Vec::new(),
    }
}

/// A multilayer material: `macro_colour` times the `details` (one per layer, weighted
/// by `mask`'s red, green, blue and alpha), tiled every `tile_m` metres, with `normal`
/// repeated `nm_mult` times per UV unit.
fn multilayer(
    look: &MaterialLook,
    fresnel: FresnelLook,
    [macro_colour, mask, normal]: [&str; 3],
    details: [&str; 4],
    (tile_m, nm_mult): (f64, f64),
) -> Material {
    // Step 1: lighting, then layer tiling (repeats per metre), then the fresnel terms.
    let mut m = opaque(look, MULTILAYER_SHADER);
    let per_metre = (1.0 / tile_m) as f32;
    m.properties.extend(
        [
            ("multR", per_metre),
            ("multG", per_metre),
            ("multB", per_metre),
            ("multA", per_metre),
            ("magicMult", 1.0),
            ("fresnelC", fresnel.c),
            ("fresnelEXP", fresnel.exp),
            ("fresnelMaxLevel", fresnel.max_level),
            ("tarmacSpecularMultiplier", fresnel.tarmac),
            ("detailNMMult", nm_mult as f32),
        ]
        .iter()
        .map(|&(n, v)| MaterialProperty::scalar(n, v)),
    );
    // Step 2: the four detail slots, in the mask's channel order.
    let textures = [
        macro_colour,
        mask,
        details[0],
        details[1],
        details[2],
        details[3],
    ];
    m.samplers = samplers(MULTILAYER_SAMPLERS.into_iter().zip(textures));
    m.samplers.push(Sampler {
        name: DETAIL_NM.0.into(),
        slot: DETAIL_NM.1,
        texture: normal.into(),
    });
    m
}

/// The road's and pit lane's material, over `detail` (the asphalt).
#[must_use]
pub(in crate::scene) fn road_material(
    look: &MaterialLook,
    detail: &str,
    layers: &LayerNames,
    tiles: DetailTiles,
) -> Material {
    // Every layer is the asphalt, as Mugello binds its unused layers.
    let textures = [layers.road_macro, layers.road_mask, layers.road_normal];
    multilayer(
        look,
        ROAD_FRESNEL,
        textures,
        [detail; 4],
        (tiles.road_m, road_normal_mult()),
    )
}

/// The land's, grass bands' and grass areas' material, over `detail` (the grass); with
/// the layers' land details (a site photo's classes, T-241) each layer has its own
/// instead, grass first.
#[must_use]
pub(in crate::scene) fn grass_material(
    look: &MaterialLook,
    detail: &str,
    layers: &LayerNames,
    tiles: DetailTiles,
) -> Material {
    let textures = [layers.land_macro, layers.land_mask, layers.grass_normal];
    let details = layers
        .land_details
        .map_or([detail; 4], |[b, c, d]| [detail, b, c, d]);
    multilayer(
        look,
        GRASS_FRESNEL,
        textures,
        details,
        (tiles.grass_m, grass_normal_mult()),
    )
}

/// A drivable area's material: its own `diffuse` (whose alpha sets how much grain
/// shows), the shared grain detail and its normal map.
#[must_use]
pub(in crate::scene) fn area_material(
    look: &MaterialLook,
    diffuse: &str,
    layers: &LayerNames,
    area_tile_m: f64,
) -> Material {
    // Lighting, then the detail switch, its tiling of the UV and the normal blend.
    let mut m = opaque(look, NM_DETAIL_SHADER);
    m.properties.extend(
        [
            ("useDetail", 1.0),
            (
                "detailUVMultiplier",
                (area_tile_m / AREA_GRAIN_TILE_M) as f32,
            ),
            ("detailNormalBlend", AREA_DETAIL_NORMAL_BLEND),
        ]
        .iter()
        .map(|&(n, v)| MaterialProperty::scalar(n, v)),
    );
    let textures = [
        diffuse,
        layers.area_normal,
        layers.area_maps,
        layers.area_grain,
        layers.area_grain_normal,
    ];
    m.samplers = samplers(NM_DETAIL_SAMPLERS.into_iter().zip(textures));
    m
}

#[cfg(test)]
mod tests;
