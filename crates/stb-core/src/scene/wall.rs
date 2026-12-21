//! Walls in the `.kn5` (T-022, SURF-3): each wall's meshes, standing on the ground
//! the scene has just built, with one material and texture per wall kind used.
//!
//! Every wall mesh is both drawn and a collision mesh named with the `WALL` key
//! (`01WALL1`), which AC knows built in: a car that hits it stops as at a wall,
//! and its wheels never treat it as ground. The Armco and catch fence materials are
//! alpha-tested, so the gaps under the rails and between the wires show through.

use super::material::{GRASS_LOOK, MaterialLook, material};
use crate::kn5::probe::SurfaceProbe;
use crate::kn5::{Kn5, Material, MaterialProperty, Mesh, Node, Texture};
use crate::math::Vec3;
use crate::texture::{Image, armco, concrete, crash, crash_ad, encode_dds, fence, standoff, tyres};
use crate::wall::{
    LAYER_DEPTH_M, WallKind, WallLook, WallPart, WallSection, split_wall, wall_meshes,
};

/// Side of the wall textures, pixels (2 m of wall, so about 8 mm a pixel).
pub const WALL_TEXTURE_SIDE: u32 = 256;
/// The surface key in wall mesh names, which makes AC treat them as walls.
pub const WALL_KEY: &str = "WALL";
/// Alpha below which the cut-out wall materials draw nothing.
const ALPHA_CUTOFF: f32 = 0.5;
/// The texture kind AC writes for ordinary diffuse maps.
const TEXTURE_KIND: i32 = 1;
/// Material property holding the alpha test's cut-off.
const ALPHA_REF_PROPERTY: &str = "ksAlphaRef";
/// Steel's highlight: a little shine on Armco and fence wire.
const STEEL_SPECULAR: f32 = 0.3;

/// One wall, ready for the scene.
#[derive(Debug, Clone, PartialEq)]
pub struct WallBuild {
    /// What it is, which picks its material.
    pub kind: WallKind,
    /// Height above the ground, metres.
    pub height_m: f64,
    /// Its cross-sections, at the road edge's height (the ground replaces it).
    pub sections: Vec<WallSection>,
    /// Energy diffusion layers in front of a metal barrier (0 for any other wall).
    pub layers: u8,
    /// Whether the outermost layer carries a generic advertising surface.
    pub ad: bool,
    /// Whether it is collision only: solid to a car but not drawn (the boundary wall,
    /// T-217). A wall the user places is always drawn.
    pub hidden: bool,
}

impl WallBuild {
    /// How thick the wall is across, metres: its kind's and its layers'.
    #[must_use]
    pub fn thickness_m(&self) -> f64 {
        self.kind.thickness_m() + f64::from(self.layers) * LAYER_DEPTH_M
    }
}

/// The texture file name of `look`'s material (`wall_tyrewall.dds`). A wall kind
/// stands for its own look.
#[must_use]
pub fn wall_texture_name(look: impl Into<WallLook>) -> String {
    format!("wall_{}.dds", look.into().name().to_ascii_lowercase())
}

/// The image `look` is textured with, `side` pixels square.
#[must_use]
pub fn wall_image(look: impl Into<WallLook>, side: u32) -> Image {
    match look.into() {
        WallLook::Concrete => concrete(side),
        WallLook::TyreWall => tyres(side),
        WallLook::Armco => armco(side),
        WallLook::CatchFence => fence(side),
        WallLook::Standoff => standoff(side),
        WallLook::Crash => crash(side),
        WallLook::CrashAd => crash_ad(side),
    }
}

/// Whether `look`'s texture has see-through parts, so its material is alpha-tested.
#[must_use]
pub fn is_cut_out(look: impl Into<WallLook>) -> bool {
    look.into().cut_out()
}

/// The `.kn5` material for `look`'s walls, sampling its texture. The 3D preview can
/// read the same material, so what it draws matches the export.
#[must_use]
pub fn wall_material(look: impl Into<WallLook>) -> Material {
    let look = look.into();
    // Concrete, tyres and urethane are matte, like the grass; steel shines a little.
    let shading = MaterialLook {
        name: "wall",
        specular: if look.steel() { STEEL_SPECULAR } else { 0.0 },
        ..GRASS_LOOK
    };
    let mut m = material(&shading, Some(&wall_texture_name(look)));
    m.name = format!("wall_{}", look.name().to_ascii_lowercase());
    if is_cut_out(look) {
        m.alpha_tested = true;
        m.properties.retain(|p| p.name != ALPHA_REF_PROPERTY);
        m.properties
            .push(MaterialProperty::scalar(ALPHA_REF_PROPERTY, ALPHA_CUTOFF));
    }
    m
}

/// The drawn parts of each wall in `walls`, in order.
fn parts_of(walls: &[WallBuild]) -> Vec<Vec<WallPart>> {
    walls
        .iter()
        .map(|w| split_wall(w.kind, w.layers, w.ad, &w.sections))
        .collect()
}

/// The looks the wall `parts` use, each once, in [`WallLook::ALL`] order.
fn looks_used(parts: &[Vec<WallPart>]) -> Vec<WallLook> {
    WallLook::ALL
        .into_iter()
        .filter(|l| parts.iter().flatten().any(|p| p.look == *l))
        .collect()
}

/// What the walls add to a scene: materials, textures and mesh nodes.
#[derive(Debug, Default)]
pub(super) struct WallParts {
    /// One material per kind used, to append after the scene's own.
    pub materials: Vec<Material>,
    /// Their textures.
    pub textures: Vec<Texture>,
    /// The wall meshes, named `<wall number><WALL><mesh number>`.
    pub nodes: Vec<Node>,
}

/// The parts for `walls`, standing on `ground`. Their materials are numbered from
/// `first_material`; each mesh stays under `limit` vertices.
pub(super) fn wall_parts(
    walls: &[WallBuild],
    ground: &SurfaceProbe,
    first_material: i32,
    limit: usize,
) -> WallParts {
    let drawn = parts_of(walls);
    let looks = looks_used(&drawn);
    let mut parts = WallParts::default();
    for look in &looks {
        parts.materials.push(wall_material(*look));
        parts.textures.push(Texture {
            kind: TEXTURE_KIND,
            name: wall_texture_name(*look),
            data: encode_dds(&wall_image(*look, WALL_TEXTURE_SIDE)),
        });
    }
    // Each point stands on the ground layer nearest the road edge's height.
    let on_ground = |p: Vec3| ground.nearest_height(p).unwrap_or(p.y);
    let mut number = 0;
    for (w, wall) in walls.iter().enumerate() {
        // Each part of the wall (a layered barrier has several) has its own material.
        let meshes: Vec<Mesh> = drawn[w]
            .iter()
            .flat_map(|part| {
                let index = looks.iter().position(|l| *l == part.look).unwrap_or(0);
                let material = first_material + index as i32;
                wall_meshes(
                    part.look,
                    &part.sections,
                    wall.height_m,
                    &on_ground,
                    material,
                    limit,
                )
            })
            .collect();
        for mut mesh in meshes {
            // A hidden wall still collides (it keeps its `WALL` name) but is not drawn.
            mesh.visible = !wall.hidden;
            number += 1;
            let name = format!("{:02}{WALL_KEY}{number}", w + 1);
            parts.nodes.push(Node::mesh(&name, mesh));
        }
    }
    parts
}

/// Adds `walls`, standing on `ground`, to `kn5`: their meshes under its root and
/// their materials and textures after its own, each mesh under `limit` vertices.
pub(super) fn add_walls(kn5: &mut Kn5, walls: &[WallBuild], ground: &SurfaceProbe, limit: usize) {
    let first = i32::try_from(kn5.materials.len()).unwrap_or(i32::MAX);
    let parts = wall_parts(walls, ground, first, limit);
    kn5.root.children.extend(parts.nodes);
    kn5.materials.extend(parts.materials);
    kn5.textures.extend(parts.textures);
}

#[cfg(test)]
mod tests;
