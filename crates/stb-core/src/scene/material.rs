//! The materials a track uses: their names, lighting values and shader bindings.

use crate::kn5::{Material, MaterialProperty, Sampler};

/// Name of the material the marker cubes use.
pub(super) const MARKER_MATERIAL: &str = "markers";
/// AC shader every material here uses.
const SHADER: &str = "ksPerPixel";
/// Shader sampler the diffuse texture binds to.
const DIFFUSE_SAMPLER: &str = "txDiffuse";
/// Texture slot of the diffuse sampler.
const DIFFUSE_SLOT: i32 = 0;
/// The lighting values of one material, as AC's `ksPerPixel` shader reads them.
pub(super) struct MaterialLook {
    /// Material name in the `.kn5`.
    name: &'static str,
    /// Ambient light factor.
    ambient: f32,
    /// Diffuse light factor.
    diffuse: f32,
    /// Specular highlight strength.
    specular: f32,
    /// Specular highlight sharpness.
    specular_exp: f32,
}

/// Asphalt: slightly shiny.
pub(super) const ROAD_LOOK: MaterialLook = MaterialLook {
    name: "road",
    ambient: 0.6,
    diffuse: 0.6,
    specular: 0.1,
    specular_exp: 10.0,
};
/// Grass: matte.
pub(super) const GRASS_LOOK: MaterialLook = MaterialLook {
    name: "grass",
    ambient: 0.6,
    diffuse: 0.6,
    specular: 0.0,
    specular_exp: 10.0,
};
/// Marker cubes: matte and untextured.
pub(super) const MARKER_LOOK: MaterialLook = MaterialLook {
    name: MARKER_MATERIAL,
    ambient: 0.6,
    diffuse: 0.6,
    specular: 0.0,
    specular_exp: 10.0,
};

/// A material with `look`'s lighting, sampling `texture` if there is one.
pub(super) fn material(look: &MaterialLook, texture: Option<&str>) -> Material {
    // The lighting values AC reads, plus the two it expects to find (emissive, alpha reference).
    let props = [
        ("ksAmbient", look.ambient),
        ("ksDiffuse", look.diffuse),
        ("ksSpecular", look.specular),
        ("ksSpecularEXP", look.specular_exp),
        ("ksEmissive", 0.0),
        ("ksAlphaRef", 0.0),
    ];
    Material {
        name: look.name.to_owned(),
        shader: SHADER.to_owned(),
        blend_mode: 0,
        alpha_tested: false,
        depth_mode: 0,
        properties: props
            .iter()
            .map(|&(n, v)| MaterialProperty::scalar(n, v))
            .collect(),
        samplers: texture
            .map(|t| Sampler {
                name: DIFFUSE_SAMPLER.into(),
                slot: DIFFUSE_SLOT,
                texture: t.to_owned(),
            })
            .into_iter()
            .collect(),
    }
}

#[cfg(test)]
mod tests;
