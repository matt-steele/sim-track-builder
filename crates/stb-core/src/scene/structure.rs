//! A pit road's bridges in the `.kn5` (T-220): the slab, parapets, abutments and piers
//! as concrete meshes. Parapets, abutments and piers are named for the `WALL` key like
//! every wall, so a car that hits one stops as at a wall; the slab carries no physics
//! id and no key (`BRIDGE1`), which AC reads as visual only.

use super::SceneSpec;
use super::wall::{WALL_KEY, WALL_TEXTURE_SIDE, wall_image, wall_material, wall_texture_name};
use crate::kn5::{Kn5, Node, Texture};
use crate::pit::beam_meshes;
use crate::wall::WallKind;

/// Name prefix of the slab's meshes: no physics id and no surface key, so AC draws them only.
pub const SLAB_MESH_PREFIX: &str = "BRIDGE";
/// The texture kind AC writes for ordinary diffuse maps.
const TEXTURE_KIND: i32 = 1;

/// The index of the concrete wall material in `kn5`, adding it (and its texture) when
/// the scene has no concrete wall yet.
pub(super) fn concrete_material(kn5: &mut Kn5) -> i32 {
    let material = wall_material(WallKind::Concrete);
    // Walls of concrete share one material, so reuse it when it is already there.
    let existing = kn5.materials.iter().position(|m| m.name == material.name);
    let index = existing.unwrap_or_else(|| {
        kn5.materials.push(material);
        kn5.textures.push(Texture {
            kind: TEXTURE_KIND,
            name: wall_texture_name(WallKind::Concrete),
            data: crate::texture::encode_dds(&wall_image(WallKind::Concrete, WALL_TEXTURE_SIDE)),
        });
        kn5.materials.len() - 1
    });
    i32::try_from(index).unwrap_or(i32::MAX)
}

/// How many `WALL` meshes `kn5` already holds, so new ones take the next physics ids.
pub(super) fn walls_in(kn5: &Kn5) -> usize {
    kn5.root
        .children
        .iter()
        .filter(|n| n.name.contains(WALL_KEY))
        .count()
}

/// Adds the pit road's bridges and the road's own (T-220) of `spec` to `kn5`: their
/// meshes under the root, each under `limit` vertices, and the concrete material if the
/// scene lacks it. A scene with no bridge adds nothing.
pub(super) fn add_structure(kn5: &mut Kn5, spec: &SceneSpec, limit: usize) {
    let pit_beams = spec.pit.as_ref().map_or(&[][..], |p| &p.structure[..]);
    let road = &spec.road_structure;
    if pit_beams.is_empty() && road.is_empty() {
        return;
    }
    let material = concrete_material(kn5);
    let (mut walls, mut slabs) = (walls_in(kn5), 0);
    for beam in pit_beams.iter().chain(road) {
        for mesh in beam_meshes(beam, material, limit) {
            // A part a car collides with is named a wall; the slab is only drawn.
            let name = if beam.part.collides() {
                walls += 1;
                format!("{walls:02}{WALL_KEY}{walls}")
            } else {
                slabs += 1;
                format!("{SLAB_MESH_PREFIX}{slabs}")
            };
            kn5.root.children.push(Node::mesh(&name, mesh));
        }
    }
}

#[cfg(test)]
mod tests;
