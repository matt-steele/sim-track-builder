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
    DdsFormat, Image, armco, concrete, encode_dds, encode_dds_cutout, fence, tyres,
};
use crate::wall::{WallKind, WallSection, wall_meshes};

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
    /// Whether it is collision only: solid to a car but not drawn (the boundary wall,
    /// T-217). A wall the user places is always drawn.
    pub hidden: bool,
}

/// The texture file name of `kind`'s material (`wall_tyrewall.dds`).
#[must_use]
pub fn wall_texture_name(kind: WallKind) -> String {
    format!("wall_{}.dds", kind.name().to_ascii_lowercase())
}

/// The image `kind` is textured with, `side` pixels square.
#[must_use]
pub fn wall_image(kind: WallKind, side: u32) -> Image {
    match kind {
        WallKind::Concrete => concrete(side),
        WallKind::TyreWall => tyres(side),
        WallKind::Armco => armco(side),
        WallKind::CatchFence => fence(side),
    }
}

/// Whether `kind`'s texture has see-through parts, so its material is alpha-tested.
#[must_use]
pub fn is_cut_out(kind: WallKind) -> bool {
    matches!(kind, WallKind::Armco | WallKind::CatchFence)
}

/// `kind`'s texture as the `.kn5` embeds it. A cut-out one (Armco, catch fence) is BC3
/// with mips that keep the cut-off coverage, so its gaps do not speckle at a distance;
/// the others are plain uncompressed.
#[must_use]
pub fn wall_dds(kind: WallKind) -> Vec<u8> {
    let image = wall_image(kind, WALL_TEXTURE_SIDE);
    if is_cut_out(kind) {
        // The side is a whole number of 4-pixel blocks, so BC3 always takes it; the
        // uncompressed file is the fallback.
        if let Ok(dds) = encode_dds_cutout(&image, DdsFormat::Bc3, ALPHA_CUTOFF * ALPHA_MAX) {
            return dds;
        }
    }
    encode_dds(&image)
}

/// The `.kn5` material for `kind`'s walls, sampling its texture. The 3D preview can
/// read the same material, so what it draws matches the export.
#[must_use]
pub fn wall_material(kind: WallKind) -> Material {
    // Concrete and tyres are matte, like the grass; steel shines a little.
    let steel = matches!(kind, WallKind::Armco | WallKind::CatchFence);
    let look = MaterialLook {
        name: "wall",
        specular: if steel { STEEL_SPECULAR } else { 0.0 },
        ..GRASS_LOOK
    };
    let mut m = material(&look, Some(&wall_texture_name(kind)));
    m.name = format!("wall_{}", kind.name().to_ascii_lowercase());
    if is_cut_out(kind) {
        m.alpha_tested = true;
        m.properties.retain(|p| p.name != ALPHA_REF_PROPERTY);
        m.properties
            .push(MaterialProperty::scalar(ALPHA_REF_PROPERTY, ALPHA_CUTOFF));
    }
    m
}

/// The wall kinds `walls` use, each once, in [`WallKind::ALL`] order.
fn kinds_used(walls: &[WallBuild]) -> Vec<WallKind> {
    WallKind::ALL
        .into_iter()
        .filter(|k| walls.iter().any(|w| w.kind == *k))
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
    let kinds = kinds_used(walls);
    let mut parts = WallParts::default();
    for kind in &kinds {
        parts.materials.push(wall_material(*kind));
        parts.textures.push(Texture {
            kind: TEXTURE_KIND,
            name: wall_texture_name(*kind),
            data: wall_dds(*kind),
        });
    }
    // Each point stands on the ground layer nearest the road edge's height.
    let on_ground = |p: Vec3| ground.nearest_height(p).unwrap_or(p.y);
    let mut number = 0;
    for (w, wall) in walls.iter().enumerate() {
        let index = kinds.iter().position(|k| *k == wall.kind).unwrap_or(0);
        let material = first_material + index as i32;
        let meshes: Vec<Mesh> = wall_meshes(
            wall.kind,
            &wall.sections,
            wall.height_m,
            &on_ground,
            material,
            limit,
        );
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
