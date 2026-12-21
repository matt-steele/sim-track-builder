//! Trees in the `.kn5` (T-043): every tree band's cards, standing on the ground the
//! scene has just built, merged by chunk of ground into a few meshes that all use one
//! `ksTree` material and one generated card atlas, as Mugello does.
//!
//! Tree meshes are visual only: their names carry no physics number (`TREES_1`), so
//! AC never treats a tree as ground or a wall; walls are what stop cars.

use std::sync::OnceLock;

use super::material::{GRASS_LOOK, MaterialLook, material};
use crate::kn5::probe::SurfaceProbe;
use crate::kn5::{Kn5, Material, MaterialProperty, Texture};
use crate::math::Vec3;
use crate::scenery::{Tree, tree_meshes};
use crate::texture::{DdsFormat, Image, encode_dds_cutout, tree_atlas};

/// Side of the tree card atlas, pixels: 512 a species. 2,048 waits for the scenery
/// detail setting (the proposal's slice 2).
pub const TREE_ATLAS_SIDE: u32 = 1024;
/// The atlas's file name in the `.kn5`.
pub const TREE_TEXTURE: &str = "trees.dds";
/// The shader AC draws trees with.
pub const TREE_SHADER: &str = "ksTree";
/// Prefix of tree mesh names; with no physics number in front they are visual only.
pub const TREE_MESH_PREFIX: &str = "TREES_";
/// Alpha below which a card draws nothing (Mugello's `trees_new`).
const TREE_ALPHA_REF: f32 = 0.15;
/// Largest alpha value, to turn the cut-off share into a byte level.
const ALPHA_MAX: f32 = 255.0;
/// The light a tree takes, as Mugello's trees: soft, mostly ambient, no shine.
const TREE_LOOK: MaterialLook = MaterialLook {
    name: "trees",
    ambient: 0.35,
    diffuse: 0.2,
    ..GRASS_LOOK
};
/// The texture kind AC writes for ordinary diffuse maps.
const TEXTURE_KIND: i32 = 1;
/// Material property holding the alpha test's cut-off.
const ALPHA_REF_PROPERTY: &str = "ksAlphaRef";

/// The tree card atlas, made once and kept: it is the same for every track.
#[must_use]
pub fn tree_atlas_image() -> &'static Image {
    static ATLAS: OnceLock<Image> = OnceLock::new();
    ATLAS.get_or_init(|| tree_atlas(TREE_ATLAS_SIDE))
}

/// The atlas as the `.kn5` embeds it: a BC3 (DXT5) DDS whose mips keep the cut-off coverage (no distant speckle), made once and kept.
#[must_use]
pub fn tree_atlas_dds() -> &'static [u8] {
    static DDS: OnceLock<Vec<u8>> = OnceLock::new();
    DDS.get_or_init(|| {
        // The atlas side is a whole number of 4-pixel blocks, so BC3 always takes it.
        encode_dds_cutout(
            tree_atlas_image(),
            DdsFormat::Bc3,
            TREE_ALPHA_REF * ALPHA_MAX,
        )
        .unwrap_or_default()
    })
}

/// The `.kn5` material every tree uses: `ksTree`, alpha-tested, sampling the atlas.
/// The 3D preview reads the same material.
#[must_use]
pub fn tree_material() -> Material {
    let mut m = material(&TREE_LOOK, Some(TREE_TEXTURE));
    TREE_SHADER.clone_into(&mut m.shader);
    m.alpha_tested = true;
    m.properties.retain(|p| p.name != ALPHA_REF_PROPERTY);
    m.properties
        .push(MaterialProperty::scalar(ALPHA_REF_PROPERTY, TREE_ALPHA_REF));
    m
}

/// Adds `trees`, standing on `ground`, to `kn5`: their meshes under its root, each
/// under `limit` vertices, with the tree material and atlas after its own. A tree
/// with no ground under it is left out; with no trees nothing is added.
pub(super) fn add_trees(kn5: &mut Kn5, trees: &[Tree], ground: &SurfaceProbe, limit: usize) {
    // Each tree stands on the ground layer nearest its guessed base height.
    let under = |t: &Tree| ground.nearest_height(Vec3::new(t.at.0, t.base_m, -t.at.1));
    let material = i32::try_from(kn5.materials.len()).unwrap_or(i32::MAX);
    let meshes = tree_meshes(trees, &under, material, limit);
    if meshes.is_empty() {
        return;
    }
    for (number, (_, mesh)) in meshes.into_iter().enumerate() {
        let name = format!("{TREE_MESH_PREFIX}{}", number + 1);
        kn5.root.children.push(crate::kn5::Node::mesh(&name, mesh));
    }
    kn5.materials.push(tree_material());
    kn5.textures.push(Texture {
        kind: TEXTURE_KIND,
        name: TREE_TEXTURE.to_owned(),
        data: tree_atlas_dds().to_vec(),
    });
}

#[cfg(test)]
mod tests;
