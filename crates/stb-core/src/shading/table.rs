//! The AC-to-Godot mapping tables (T-057): which `.kn5` material property feeds
//! which shader uniform, with the value used when a material leaves it out, and
//! which texture sampler binds to which uniform. `docs/shaders/AC_MAPPING.md`
//! explains each row; keep the two in step.

use super::ShaderFamily;

/// One scalar property: the AC name, our uniform name and its default.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropertyRow {
    /// Property name in the `.kn5`, such as `ksDiffuse`.
    pub ac: &'static str,
    /// Uniform name in our shaders, such as `ks_diffuse`.
    pub uniform: &'static str,
    /// Value used when the material has no such property. The lighting defaults
    /// are Mugello's most common values.
    pub default: f32,
}

/// One texture binding: the AC sampler name and our uniform name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SamplerRow {
    /// Sampler name in the `.kn5`, such as `txDiffuse`.
    pub ac: &'static str,
    /// Uniform name in our shaders, such as `tx_diffuse`.
    pub uniform: &'static str,
}

/// Shorthand for a [`PropertyRow`].
const fn prop(ac: &'static str, uniform: &'static str, default: f32) -> PropertyRow {
    PropertyRow {
        ac,
        uniform,
        default,
    }
}

/// Shorthand for a [`SamplerRow`].
const fn tex(ac: &'static str, uniform: &'static str) -> SamplerRow {
    SamplerRow { ac, uniform }
}

/// AC's emissive colour property (a `vec3`), and its uniform.
pub const EMISSIVE_PROPERTY: &str = "ksEmissive";
/// Uniform the emissive colour feeds.
pub const EMISSIVE_UNIFORM: &str = "ks_emissive";
/// Uniform set to 1 when the material binds a normal map, else 0.
pub const NORMAL_MAP_FLAG: &str = "use_normal_map";
/// The sampler whose presence sets [`NORMAL_MAP_FLAG`].
pub const NORMAL_SAMPLER: &str = "txNormal";
/// Uniform set to 1 when the material binds its family's detail normal map
/// ([`DETAIL_NORMAL_SAMPLERS`]), else 0 (T-165).
pub const DETAIL_NORMAL_FLAG: &str = "use_detail_normal_map";
/// The detail normal map sampler of each family: `ksPerPixelMultiMap_NMDetail`'s
/// `txNormalDetail` (lit) and `ksMultilayer_fresnel_nm`'s `txDetailNM` (multilayer).
pub const DETAIL_NORMAL_SAMPLERS: [&str; 2] = ["txNormalDetail", "txDetailNM"];
/// Uniform set to 1 for AC's `ksMultilayer_fresnel*` shaders, whose sun highlight
/// strength is a view-dependent fresnel term instead of `ksSpecular` (T-165).
pub const FRESNEL_SPECULAR_FLAG: &str = "use_fresnel_specular";
/// What the AC shader names that use the fresnel highlight contain.
pub const FRESNEL_SHADER_MARK: &str = "_fresnel";

/// Properties every family reads: AC's lighting model, alpha and fresnel.
pub const COMMON_PROPERTIES: [PropertyRow; 8] = [
    prop("ksAmbient", "ks_ambient", 0.4),
    prop("ksDiffuse", "ks_diffuse", 0.4),
    prop("ksSpecular", "ks_specular", 0.0),
    prop("ksSpecularEXP", "ks_specular_exp", 10.0),
    prop("ksAlphaRef", "ks_alpha_ref", 0.0),
    prop("fresnelC", "fresnel_c", 0.0),
    prop("fresnelEXP", "fresnel_exp", 1.0),
    prop("fresnelMaxLevel", "fresnel_max_level", 0.0),
];

/// Extra properties of the lit family: blend alpha, the `MultiMap` detail map, and
/// how strongly `NMDetail`'s detail normal map bends the surface.
pub const LIT_PROPERTIES: [PropertyRow; 4] = [
    prop("alpha", "ks_alpha", 1.0),
    prop("useDetail", "use_detail", 0.0),
    prop("detailUVMultiplier", "detail_uv_multiplier", 1.0),
    prop("detailNormalBlend", "detail_normal_blend", 0.0),
];

/// Extra properties of the multilayer family: each detail layer's repeats per
/// metre of world X and Z, the overall brightness factor, the detail normal map's
/// tiling of the mesh UV (0, Mugello's road value, samples one texel), and the
/// fresnel highlight's strength.
pub const MULTILAYER_PROPERTIES: [PropertyRow; 7] = [
    prop("multR", "mult_r", 1.0),
    prop("multG", "mult_g", 1.0),
    prop("multB", "mult_b", 1.0),
    prop("multA", "mult_a", 1.0),
    prop("magicMult", "magic_mult", 1.0),
    prop("detailNMMult", "detail_nm_mult", 0.0),
    prop(
        "tarmacSpecularMultiplier",
        "tarmac_specular_multiplier",
        1.0,
    ),
];

/// Samplers of the lit family. `txMaps` holds specular (R), gloss (G) and reflection (B).
pub const LIT_SAMPLERS: [SamplerRow; 5] = [
    tex("txDiffuse", "tx_diffuse"),
    tex(NORMAL_SAMPLER, "tx_normal"),
    tex("txMaps", "tx_maps"),
    tex("txDetail", "tx_detail"),
    tex(DETAIL_NORMAL_SAMPLERS[0], "tx_normal_detail"),
];

/// Samplers of the multilayer family: the base colour, the mask, its four layers
/// and the detail normal map.
pub const MULTILAYER_SAMPLERS: [SamplerRow; 7] = [
    tex("txDiffuse", "tx_diffuse"),
    tex("txMask", "tx_mask"),
    tex("txDetailR", "tx_detail_r"),
    tex("txDetailG", "tx_detail_g"),
    tex("txDetailB", "tx_detail_b"),
    tex("txDetailA", "tx_detail_a"),
    tex(DETAIL_NORMAL_SAMPLERS[1], "tx_detail_nm"),
];

/// Every scalar property `family` reads, common ones first.
#[must_use]
pub fn properties(family: ShaderFamily) -> Vec<PropertyRow> {
    let extra: &[PropertyRow] = match family {
        ShaderFamily::Lit => &LIT_PROPERTIES,
        ShaderFamily::Multilayer => &MULTILAYER_PROPERTIES,
    };
    COMMON_PROPERTIES.iter().chain(extra).copied().collect()
}

/// Every sampler `family` binds.
#[must_use]
pub fn samplers(family: ShaderFamily) -> &'static [SamplerRow] {
    match family {
        ShaderFamily::Lit => &LIT_SAMPLERS,
        ShaderFamily::Multilayer => &MULTILAYER_SAMPLERS,
    }
}

#[cfg(test)]
mod tests;
