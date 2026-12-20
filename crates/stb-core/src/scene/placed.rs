//! Placed structures in the `.kn5` (T-047): each simple structure's boxes standing on
//! the ground the scene has just built, as meshes of the concrete material.
//!
//! The meshes are named `STRUCT_<kind>_<id>_<n>` (see [`structure_mesh_names`]): the
//! kind is the tag the Blender polish stage reads, and with no physics number in front
//! AC only draws them. A structure cars collide with also gets hidden copies named as
//! walls (`NNWALLn`), which carry the physics. A structure with no ground under it is
//! left out.

use super::custom::{image_material, part_meshes};
use super::structure::{concrete_material, walls_in};
use super::wall::WALL_KEY;
use crate::kn5::probe::SurfaceProbe;
use crate::kn5::{Kn5, Mesh, Node};
use crate::pit::beam_meshes;
use crate::scenery::custom::DecorImage;
use crate::scenery::library::{self, Lod};
use crate::scenery::{
    Structure, sign_panel, structure_beams, structure_beams_lod, structure_mesh_names,
    structure_mesh_names_lod,
};
use crate::texture::decode_png;

/// Adds `structures`, standing on `ground`, to `kn5`: one mesh per box under its root,
/// each under `limit` vertices, with the concrete material if the scene lacks it. With
/// no structure standing on ground nothing is added.
pub(super) fn add_placed(
    kn5: &mut Kn5,
    structures: &[Structure],
    images: &[DecorImage],
    ground: &SurfaceProbe,
    limit: usize,
) {
    // Step 1: every surface under a spot, lowest first, as each structure's base is taken from them.
    let layers = |x: f64, z: f64| ground.heights_at(x, z);
    let standing: Vec<(&Structure, f64)> = structures
        .iter()
        .filter_map(|s| Some((s, s.base_height(&layers)?)))
        .collect();
    if standing.is_empty() {
        return;
    }
    // Step 2: one mesh per box, named for the kind and id.
    let material = concrete_material(kn5);
    let mut walls = walls_in(kn5);
    for (structure, base_m) in standing {
        let names = structure_mesh_names(structure);
        let boxes = boxes_of(kn5, structure, images, base_m, (material, limit));
        for (name, mesh) in names.iter().zip(boxes) {
            // A solid structure also gets a hidden copy named as a wall, which is what
            // stops a car; the drawn box keeps its tag name and no physics number.
            if structure.collides {
                walls += 1;
                let mut solid = mesh.clone();
                (solid.visible, solid.cast_shadows) = (false, false);
                let solid_name = format!("{walls:02}{WALL_KEY}{walls}");
                kn5.root.children.push(Node::mesh(&solid_name, solid));
            }
            let mut drawn = mesh;
            // A library model's detailed boxes are drawn only up to its swap distance.
            if let Some(m) = structure.model.as_deref().and_then(library::model) {
                drawn.lod_out = swap_m(m);
            }
            kn5.root.children.push(Node::mesh(name, drawn));
        }
        add_low_lod(kn5, structure, base_m, (material, limit));
    }
}

/// The swap distance of `m` as a kn5 LOD value.
#[allow(clippy::cast_possible_truncation)]
fn swap_m(m: &library::LibraryModel) -> f32 {
    m.swap_distance_m as f32
}

/// For a structure that names a library model, adds its low variant: one box drawn only
/// past the model's swap distance (kn5 `lod_in`; `lod_out` 0 means no limit).
fn add_low_lod(kn5: &mut Kn5, s: &Structure, base_m: f64, (material, limit): (i32, usize)) {
    let Some(model) = s.model.as_deref().and_then(library::model) else {
        return;
    };
    let names = structure_mesh_names_lod(s, Lod::Low);
    let boxes = structure_beams_lod(s, base_m, Lod::Low);
    for (name, beam) in names.iter().zip(&boxes) {
        // One box is far under the vertex limit, so it is always exactly one mesh.
        let meshes = beam_meshes(beam, material, limit);
        debug_assert_eq!(meshes.len(), 1, "a low box is one mesh");
        for mut mesh in meshes {
            mesh.lod_in = swap_m(model);
            kn5.root.children.push(Node::mesh(name, mesh));
        }
    }
}

/// The one mesh per box `s` is drawn with, standing with its base at `base_m`: plain
/// boxes of the concrete material `material`, or, for a sign showing a picture, its
/// panel textured with the picture (its one box). Each is under `limit` vertices.
fn boxes_of(
    kn5: &mut Kn5,
    s: &Structure,
    images: &[DecorImage],
    base_m: f64,
    (material, limit): (i32, usize),
) -> Vec<Mesh> {
    // Step 1: a picture the track holds and that decodes.
    let picture = s
        .face
        .as_ref()
        .and_then(|f| f.image.as_ref())
        .and_then(|id| images.iter().find(|i| &i.id == id))
        .and_then(|i| Some((i, decode_png(&i.png).ok()?)));
    if let (Some((image, pixels)), Some(panel)) = (picture, sign_panel(s, base_m)) {
        let name = format!("sign_{}", image.id);
        let textured = image_material(kn5, &name, &pixels);
        return part_meshes(&panel, textured, limit)
            .into_iter()
            .take(1)
            .collect();
    }
    // Step 2: otherwise the plain boxes. A box is far under the vertex limit, so it is
    // always one mesh.
    structure_beams(s, base_m)
        .iter()
        .filter_map(|beam| beam_meshes(beam, material, limit).into_iter().next())
        .collect()
}

#[cfg(test)]
mod tests;
