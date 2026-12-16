//! Every multilayer and detail-normal material binds the textures its shader samples
//! (T-165), and its tiling values are usable numbers.
//!
//! AC draws a sampler with nothing bound as black or white depending on the slot,
//! so a missing layer shows as a wrong colour, not an error in the log. The rules
//! follow the shader maths in `docs/shaders/AC_MAPPING.md`.

use stb_core::kn5::{Kn5, Material};

use super::parsed_kn5s;
use crate::check::{Check, Finding};
use crate::track::TrackFolder;

/// Prefix of every AC multilayer shader name.
const MULTILAYER_PREFIX: &str = "ksMultilayer";
/// Samplers every multilayer shader reads: macro colour, mask, four detail layers.
const MULTILAYER_SAMPLERS: [&str; 6] = [
    "txDiffuse",
    "txMask",
    "txDetailR",
    "txDetailG",
    "txDetailB",
    "txDetailA",
];
/// The multilayer shader that adds a detail normal map.
const FRESNEL_NM_SHADER: &str = "ksMultilayer_fresnel_nm";
/// Its detail normal sampler, read when `detailNMMult` is above 0.
const DETAIL_NM_SAMPLER: &str = "txDetailNM";
/// Repeats of the detail normal map per UV unit.
const DETAIL_NM_MULT: &str = "detailNMMult";
/// The per-pixel shader with a detail texture and a detail normal map.
const NM_DETAIL_SHADER: &str = "ksPerPixelMultiMap_NMDetail";
/// Its switch for the detail texture.
const USE_DETAIL: &str = "useDetail";
/// Samplers it reads when the detail is on.
const NM_DETAIL_SAMPLERS: [&str; 2] = ["txDetail", "txNormalDetail"];
/// Values that scale texture coordinates, which must be finite.
const TILING: [&str; 7] = [
    "multR",
    "multG",
    "multB",
    "multA",
    "detailNMMult",
    "detailUVMultiplier",
    "detailNormalBlend",
];

/// Checks the samplers and tiling of layered materials.
pub struct Materials;

impl Check for Materials {
    fn id(&self) -> &'static str {
        "materials"
    }

    fn description(&self) -> &'static str {
        "multilayer and detail-normal materials bind every texture they sample"
    }

    fn run(&self, track: &TrackFolder) -> Vec<Finding> {
        // Each material of each model that parsed.
        let mut out = Vec::new();
        for (file, kn5) in parsed_kn5s(track) {
            for material in &kn5.materials {
                check_material(file, kn5, material, &mut out);
            }
        }
        out
    }
}

/// The scalar value of `material`'s property `name`, if it has one.
fn property(material: &Material, name: &str) -> Option<f32> {
    material
        .properties
        .iter()
        .find(|p| p.name == name)
        .map(|p| p.value)
}

/// The samplers `material`'s shader reads, given its switches.
fn needed_samplers(material: &Material) -> Vec<&'static str> {
    // Step 1: every multilayer shader reads the six layer samplers.
    let shader = material.shader.as_str();
    let mut needed = Vec::new();
    if shader.starts_with(MULTILAYER_PREFIX) {
        needed.extend(MULTILAYER_SAMPLERS);
    }
    // Step 2: the switched extras.
    if shader == FRESNEL_NM_SHADER && property(material, DETAIL_NM_MULT).unwrap_or(0.0) > 0.0 {
        needed.push(DETAIL_NM_SAMPLER);
    }
    if shader == NM_DETAIL_SHADER && property(material, USE_DETAIL).unwrap_or(0.0) > 0.0 {
        needed.extend(NM_DETAIL_SAMPLERS);
    }
    needed
}

/// Reports `material`'s non-finite tiling values (errors), and samplers its shader
/// reads that are unbound or name a texture `kn5` lacks (warnings).
fn check_material(file: &str, kn5: &Kn5, material: &Material, out: &mut Vec<Finding>) {
    // Step 1: tiling values must be numbers.
    let name = &material.name;
    for key in TILING {
        if let Some(v) = property(material, key)
            && !v.is_finite()
        {
            out.push(Finding::error(
                file,
                format!("material {name}: {key} is {v}"),
            ));
        }
    }
    // Step 2: every sampler the shader reads is bound to a texture in the model.
    for sampler in needed_samplers(material) {
        match material.samplers.iter().find(|s| s.name == sampler) {
            None => out.push(Finding::warning(
                file,
                format!(
                    "material {name} ({}) does not bind {sampler}",
                    material.shader
                ),
            )),
            Some(s) if !kn5.textures.iter().any(|t| t.name == s.texture) => {
                out.push(Finding::warning(
                    file,
                    format!(
                        "material {name}: {sampler} names missing texture {}",
                        s.texture
                    ),
                ));
            }
            Some(_) => {}
        }
    }
}

#[cfg(test)]
mod tests;
