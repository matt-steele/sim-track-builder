//! Our own track shaders' view of a `.kn5` material (T-057, EXP-2, VIZ-7).
//!
//! Formula Libre draws AC1 content with Godot shaders driven by a few AC shader
//! parameters, and adopts the track shaders this tool ships (`godot/shaders/`).
//! This module is the engine-free half: it reads a material's AC shader name,
//! properties and samplers and says which of our shaders draws it and with what
//! uniform values and textures. The tables are in [`table`]; the 3D preview and
//! any other Godot viewer only copy the result into a `ShaderMaterial`.

pub mod table;
mod variant;

pub use variant::{AlphaMode, SHADER_DIR, ShaderFamily, ShaderVariant};

use crate::export::SurfaceTexture;
use crate::kn5::{Material, MaterialProperty};
use crate::scene::{Surface, surface_material};
use table::{EMISSIVE_PROPERTY, NORMAL_MAP_FLAG, NORMAL_SAMPLER};

/// How one of our shaders draws a material: the shader, its uniforms and its textures.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackShading {
    /// Which shader file draws it.
    pub variant: ShaderVariant,
    /// Scalar uniforms with their values, in table order, then the normal map flag.
    pub floats: Vec<(&'static str, f32)>,
    /// The emissive colour, linear RGB (uniform [`table::EMISSIVE_UNIFORM`]).
    pub emissive: [f32; 3],
    /// Texture uniforms with the `.kn5` texture name each binds.
    pub textures: Vec<(&'static str, String)>,
    /// AC properties and samplers the material has that our shaders do not read,
    /// so a viewer can report them (for example `txDetailNM`).
    pub ignored: Vec<String>,
}

impl TrackShading {
    /// The value of scalar uniform `uniform`, if this shading sets it.
    #[must_use]
    pub fn float(&self, uniform: &str) -> Option<f32> {
        self.floats
            .iter()
            .find(|(n, _)| *n == uniform)
            .map(|&(_, v)| v)
    }
}

/// The emissive colour a property carries: its `vec3`, or the scalar on all three
/// channels when the vector is empty (files that store emissive as one number).
fn emissive_of(property: &MaterialProperty) -> [f32; 3] {
    // Exactly zero means "not stored", so an exact test is what is wanted here.
    if property.v3.iter().all(|&c| c == 0.0) {
        [property.value; 3]
    } else {
        property.v3
    }
}

/// How our shaders draw `material`.
#[must_use]
pub fn shading_of(material: &Material) -> TrackShading {
    // Step 1: the shader file, and the rows that family reads.
    let variant = ShaderVariant::of(material);
    let rows = table::properties(variant.family);
    let sampler_rows = table::samplers(variant.family);
    let find = |name: &str| material.properties.iter().find(|p| p.name == name);
    // Step 2: every scalar uniform, from the material or the table's default.
    let mut floats: Vec<(&'static str, f32)> = rows
        .iter()
        .map(|r| (r.uniform, find(r.ac).map_or(r.default, |p| p.value)))
        .collect();
    let has_normal = material.samplers.iter().any(|s| s.name == NORMAL_SAMPLER);
    let flag = sampler_rows.iter().any(|r| r.ac == NORMAL_SAMPLER) && has_normal;
    floats.push((NORMAL_MAP_FLAG, f32::from(u8::from(flag))));
    // Step 3: the textures the family binds, in the material's order.
    let textures = material
        .samplers
        .iter()
        .filter_map(|s| {
            let row = sampler_rows.iter().find(|r| r.ac == s.name)?;
            Some((row.uniform, s.texture.clone()))
        })
        .collect();
    // Step 4: whatever the material has that no row reads.
    let read = |name: &str| name == EMISSIVE_PROPERTY || rows.iter().any(|r| r.ac == name);
    let ignored_props = material
        .properties
        .iter()
        .map(|p| &p.name)
        .filter(|n| !read(n));
    let ignored_samplers = material
        .samplers
        .iter()
        .map(|s| &s.name)
        .filter(|n| !sampler_rows.iter().any(|r| r.ac == n.as_str()));
    TrackShading {
        variant,
        floats,
        emissive: find(EMISSIVE_PROPERTY).map_or([0.0; 3], emissive_of),
        textures,
        ignored: ignored_props.chain(ignored_samplers).cloned().collect(),
    }
}

/// How our shaders draw `surface` as the export writes it, and the procedural
/// texture its diffuse sampler binds. The 3D preview uses this, so it shows the
/// exported look without writing a `.kn5`.
#[must_use]
pub fn surface_shading(surface: Surface) -> (TrackShading, SurfaceTexture) {
    let texture = SurfaceTexture::for_surface(surface);
    let shading = shading_of(&surface_material(surface, texture.file_name()));
    (shading, texture)
}

#[cfg(test)]
mod tests;
