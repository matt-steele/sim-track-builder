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
use crate::texture::{
    DdsFormat, Image, armco, concrete, crash, crash_ad, encode_dds, encode_dds_cutout, fence,
    standoff, tyres,
};
use crate::wall::{
    LAYER_DEPTH_M, WallKind, WallLook, WallPart, WallSection, detail_meshes, split_wall,
    wall_meshes,
};

/// Side of the wall textures, pixels (2 m of wall, so about 8 mm a pixel).
pub const WALL_TEXTURE_SIDE: u32 = 256;
/// The surface key in wall mesh names, which makes AC treat them as walls.
pub const WALL_KEY: &str = "WALL";
/// Start of the name of a wall's drawn detail meshes (`WALLDETAIL01_1`): no leading
/// number, so AC reads them as visual only.
pub const DETAIL_KEY: &str = "WALLDETAIL";
/// Alpha below which the cut-out wall materials draw nothing.
const ALPHA_CUTOFF: f32 = 0.5;
/// The texture kind AC writes for ordinary diffuse maps.
const TEXTURE_KIND: i32 = 1;
/// Material property holding the alpha test's cut-off.
const ALPHA_REF_PROPERTY: &str = "ksAlphaRef";
/// Top of the 0 to 255 alpha range the cut-off is scaled to.
const ALPHA_MAX: f32 = 255.0;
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

/// `look`'s texture as the `.kn5` embeds it. A cut-out one (Armco, catch fence,
/// standoffs) is BC3 with mips that keep the cut-off coverage, so its gaps do not
/// speckle at a distance; the others are plain uncompressed.
#[must_use]
pub fn wall_dds(look: impl Into<WallLook>) -> Vec<u8> {
    let look = look.into();
    let image = wall_image(look, WALL_TEXTURE_SIDE);
    if is_cut_out(look) {
        // The side is a whole number of 4-pixel blocks, so BC3 always takes it; the
        // uncompressed file is the fallback.
        if let Ok(dds) = encode_dds_cutout(&image, DdsFormat::Bc3, ALPHA_CUTOFF * ALPHA_MAX) {
            return dds;
        }
    }
    encode_dds(&image)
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

/// The meshes of one `wall` made of `parts`: the collision meshes (boxes), and the
/// detail meshes drawn in place of the boxes of the parts that have detail (T-291).
/// Material numbers follow `looks` from `first_material`.
fn wall_meshes_of(
    wall: &WallBuild,
    parts: &[WallPart],
    looks: &[WallLook],
    first_material: i32,
    on_ground: &dyn Fn(Vec3) -> f64,
    limit: usize,
) -> (Vec<Mesh>, Vec<Mesh>) {
    let (mut solid, mut detail) = (Vec::new(), Vec::new());
    for part in parts {
        let index = looks.iter().position(|l| *l == part.look).unwrap_or(0);
        let material = first_material + index as i32;
        let height = wall.height_m;
        let boxes = wall_meshes(
            part.look,
            &part.sections,
            height,
            on_ground,
            material,
            limit,
        );
        // A hidden wall still collides (it keeps its `WALL` name) but is not drawn.
        let shape = if wall.hidden {
            None
        } else {
            detail_meshes(
                part.look,
                &part.sections,
                height,
                on_ground,
                material,
                limit,
            )
        };
        // A detailed part collides as its box, which is then not drawn.
        let drawn_boxes = shape.is_none() && !wall.hidden;
        solid.extend(boxes.into_iter().map(|mut m| {
            m.visible = drawn_boxes;
            m
        }));
        detail.extend(shape.unwrap_or_default());
    }
    (solid, detail)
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
            data: wall_dds(*look),
        });
    }
    // Each point stands on the ground layer nearest the road edge's height.
    let on_ground = |p: Vec3| ground.nearest_height(p).unwrap_or(p.y);
    let mut number = 0;
    for (w, wall) in walls.iter().enumerate() {
        let (solid, detail) =
            wall_meshes_of(wall, &drawn[w], &looks, first_material, &on_ground, limit);
        // Collision first, as `NNWALLn`; the detail follows under a name AC reads as
        // visual only.
        for mesh in solid {
            number += 1;
            let name = format!("{:02}{WALL_KEY}{number}", w + 1);
            parts.nodes.push(Node::mesh(&name, mesh));
        }
        for (n, mesh) in detail.into_iter().enumerate() {
            let name = format!("{DETAIL_KEY}{:02}_{}", w + 1, n + 1);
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
