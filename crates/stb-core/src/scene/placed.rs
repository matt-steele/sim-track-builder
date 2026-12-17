//! Placed structures in the `.kn5` (T-047): each simple structure's boxes standing on
//! the ground the scene has just built, as meshes of the concrete material.
//!
//! The meshes are named `STRUCT_<kind>_<id>_<n>` (see [`structure_mesh_names`]): the
//! kind is the tag the Blender polish stage reads, and with no physics number in front
//! AC only draws them. A structure cars collide with also gets hidden copies named as
//! walls (`NNWALLn`), which carry the physics. A structure with no ground under it is
//! left out.

use super::structure::{concrete_material, walls_in};
use super::wall::WALL_KEY;
use crate::kn5::probe::SurfaceProbe;
use crate::kn5::{Kn5, Node};
use crate::pit::beam_meshes;
use crate::scenery::{Structure, structure_beams, structure_mesh_names};

/// Adds `structures`, standing on `ground`, to `kn5`: one mesh per box under its root,
/// each under `limit` vertices, with the concrete material if the scene lacks it. With
/// no structure standing on ground nothing is added.
pub(super) fn add_placed(
    kn5: &mut Kn5,
    structures: &[Structure],
    ground: &SurfaceProbe,
    limit: usize,
) {
    // Step 1: the lowest surface under a spot, as every structure's base is taken from it.
    let lowest = |x: f64, z: f64| ground.heights_at(x, z).first().copied();
    let standing: Vec<(&Structure, f64)> = structures
        .iter()
        .filter_map(|s| Some((s, s.base_height(&lowest)?)))
        .collect();
    if standing.is_empty() {
        return;
    }
    // Step 2: one mesh per box, named for the kind and id.
    let material = concrete_material(kn5);
    let mut walls = walls_in(kn5);
    for (structure, base_m) in standing {
        let names = structure_mesh_names(structure);
        for (name, beam) in names.iter().zip(structure_beams(structure, base_m)) {
            // A box is far under the vertex limit, so it is always one mesh.
            let Some(mesh) = beam_meshes(&beam, material, limit).into_iter().next() else {
                continue;
            };
            // A solid structure also gets a hidden copy named as a wall, which is what
            // stops a car; the drawn box keeps its tag name and no physics number.
            if structure.collides {
                walls += 1;
                let mut solid = mesh.clone();
                (solid.visible, solid.cast_shadows) = (false, false);
                let solid_name = format!("{walls:02}{WALL_KEY}{walls}");
                kn5.root.children.push(Node::mesh(&solid_name, solid));
            }
            kn5.root.children.push(Node::mesh(name, mesh));
        }
    }
}

#[cfg(test)]
mod tests;
