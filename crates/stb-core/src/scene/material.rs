//! The materials a track uses: their names, lighting values and shader bindings.

use super::Surface;
use crate::kn5::{Material, MaterialProperty, Sampler, Texture};

/// Material indices, matching the order [`scene_materials`] writes them.
pub(super) const ROAD_MATERIAL_INDEX: i32 = 0;
/// Index of the grass material.
pub(super) const GRASS_MATERIAL_INDEX: i32 = 1;
/// Index of the marker material.
pub(super) const MARKER_MATERIAL_INDEX: i32 = 2;
/// Index of the runoff material, written after the marker one when the track has areas.
pub(super) const RUNOFF_MATERIAL_INDEX: i32 = 3;
/// Index of the gravel material.
pub(super) const GRAVEL_MATERIAL_INDEX: i32 = 4;
/// Index of the sand material.
pub(super) const SAND_MATERIAL_INDEX: i32 = 5;

/// Index of the kerb material when the track has areas (after sand).
pub(super) const KERB_MATERIAL_AFTER_AREAS: i32 = 6;
/// Index of the kerb material when the track has no areas (after the markers).
pub(super) const KERB_MATERIAL_NO_AREAS: i32 = 3;

/// The kerb material's index: last, after the area materials when there are any.
pub(super) fn kerb_material_index(with_areas: bool) -> i32 {
    if with_areas {
        KERB_MATERIAL_AFTER_AREAS
    } else {
        KERB_MATERIAL_NO_AREAS
    }
}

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
    pub(super) name: &'static str,
    /// Ambient light factor.
    pub(super) ambient: f32,
    /// Diffuse light factor.
    pub(super) diffuse: f32,
    /// Specular highlight strength.
    pub(super) specular: f32,
    /// Specular highlight sharpness.
    pub(super) specular_exp: f32,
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
/// Asphalt runoff: as the road.
pub(super) const RUNOFF_LOOK: MaterialLook = MaterialLook {
    name: "runoff",
    ..ROAD_LOOK
};
/// Gravel: matte.
pub(super) const GRAVEL_LOOK: MaterialLook = MaterialLook {
    name: "gravel",
    ..GRASS_LOOK
};
/// Sand: matte.
pub(super) const SAND_LOOK: MaterialLook = MaterialLook {
    name: "sand",
    ..GRASS_LOOK
};
/// Kerbs: painted concrete, a little shiny.
pub(super) const KERB_LOOK: MaterialLook = MaterialLook {
    name: "kerb",
    ..ROAD_LOOK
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

/// The textures the materials sample. Each is a whole DDS file.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneAssets {
    /// Road texture, named by its `name` field in the `.kn5`.
    pub road: Texture,
    /// Grass texture.
    pub grass: Texture,
    /// Runoff, gravel and sand textures, needed when the spec has areas.
    pub areas: Option<AreaTextures>,
    /// The kerb texture, needed when the spec has kerbs (T-020).
    pub kerb: Option<Texture>,
}

/// The textures of the off-track area surfaces.
#[derive(Debug, Clone, PartialEq)]
pub struct AreaTextures {
    /// Asphalt runoff texture.
    pub runoff: Texture,
    /// Gravel texture.
    pub gravel: Texture,
    /// Sand texture.
    pub sand: Texture,
}

/// The lighting look a surface's meshes are exported with (the pit lane is road).
fn look_of(surface: Surface) -> &'static MaterialLook {
    match surface {
        Surface::Road | Surface::Pit => &ROAD_LOOK,
        Surface::Grass => &GRASS_LOOK,
        Surface::Runoff => &RUNOFF_LOOK,
        Surface::Gravel => &GRAVEL_LOOK,
        Surface::Sand => &SAND_LOOK,
        Surface::Kerb => &KERB_LOOK,
    }
}

/// The `.kn5` material `surface`'s meshes are exported with, sampling `texture`.
/// The 3D preview reads the same material (T-057), so what it draws matches the export.
#[must_use]
pub fn surface_material(surface: Surface, texture: &str) -> Material {
    material(look_of(surface), Some(texture))
}

/// The material index each surface's meshes use.
pub(super) fn material_of(surface: Surface) -> i32 {
    match surface {
        Surface::Road | Surface::Pit => ROAD_MATERIAL_INDEX,
        Surface::Grass => GRASS_MATERIAL_INDEX,
        Surface::Runoff => RUNOFF_MATERIAL_INDEX,
        Surface::Gravel => GRAVEL_MATERIAL_INDEX,
        Surface::Sand => SAND_MATERIAL_INDEX,
        // Kerbs come after every other material; see `kerb_material_index`.
        Surface::Kerb => KERB_MATERIAL_AFTER_AREAS,
    }
}

/// The scene's materials and the textures they sample, in index order: road, grass,
/// markers, then (only `with_areas`, and when the assets have them) runoff, gravel and
/// sand, then (only `with_kerbs`, and when the assets have it) the kerb.
pub(super) fn scene_materials(
    assets: SceneAssets,
    with_areas: bool,
    with_kerbs: bool,
) -> (Vec<Material>, Vec<Texture>) {
    let mut materials = vec![
        material(&ROAD_LOOK, Some(&assets.road.name)),
        material(&GRASS_LOOK, Some(&assets.grass.name)),
        material(&MARKER_LOOK, None),
    ];
    let mut textures = vec![assets.road, assets.grass];
    if let Some(areas) = assets.areas.filter(|_| with_areas) {
        for (look, texture) in [
            (&RUNOFF_LOOK, areas.runoff),
            (&GRAVEL_LOOK, areas.gravel),
            (&SAND_LOOK, areas.sand),
        ] {
            materials.push(material(look, Some(&texture.name)));
            textures.push(texture);
        }
    }
    if let Some(kerb) = assets.kerb.filter(|_| with_kerbs) {
        materials.push(material(&KERB_LOOK, Some(&kerb.name)));
        textures.push(kerb);
    }
    (materials, textures)
}

#[cfg(test)]
mod tests;
