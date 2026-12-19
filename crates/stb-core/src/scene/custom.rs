//! Custom meshes in the `.kn5` (T-276): each custom item's triangles standing on the
//! ground the scene has just built, with a material and texture per mesh material.
//!
//! They are graphics only. The nodes are named `STRUCT_custom_<id>_<n>` with no physics
//! number, so AC draws them and a car drives through, whatever the item's `collides`.

use std::collections::HashMap;

use super::material::{GRASS_LOOK, material};
use crate::kn5::probe::SurfaceProbe;
use crate::kn5::{Kn5, Mesh, Node, Texture, Vertex};
use crate::mesh::ground_mesh;
use crate::scenery::custom::{CustomAsset, PlacedPart, custom_mesh_prefix, place};
use crate::scenery::{Structure, StructureKind};
use crate::texture::{Image, decode_png, encode_dds};

/// The texture kind AC writes for ordinary diffuse maps.
const TEXTURE_KIND: i32 = 1;
/// Side of the flat texture a material with no image gets, pixels (DDS blocks are 4).
const FLAT_SIDE: u32 = 4;
/// Unit tangent along the mesh's x, which a plain diffuse material never reads.
const TANGENT: [f32; 3] = [1.0, 0.0, 0.0];

/// The name of the kn5 material (and its texture's stem) for material `index` of `asset`.
fn material_name(asset: &str, index: usize) -> String {
    format!("custom_{asset}_{index}")
}

/// The index in `kn5` of the material named `name` showing `image`, adding it and its
/// texture (`<name>.dds`) the first time.
pub(super) fn image_material(kn5: &mut Kn5, name: &str, image: &Image) -> i32 {
    if let Some(at) = kn5.materials.iter().position(|m| m.name == name) {
        return at as i32;
    }
    let texture = format!("{name}.dds");
    kn5.textures.push(Texture {
        kind: TEXTURE_KIND,
        name: texture.clone(),
        data: encode_dds(image),
    });
    let mut m = material(&GRASS_LOOK, Some(&texture));
    name.clone_into(&mut m.name);
    kn5.materials.push(m);
    (kn5.materials.len() - 1) as i32
}

/// The index in `kn5` of the material for material `index` of `asset`'s mesh. The
/// texture is the material's image, or a flat patch of its colour.
fn material_index(kn5: &mut Kn5, asset: &CustomAsset, index: usize) -> i32 {
    let source = &asset.mesh.materials[index];
    let image = source
        .image
        .and_then(|i| decode_png(&asset.mesh.images[i].png).ok())
        .unwrap_or_else(|| flat(source.colour));
    image_material(kn5, &material_name(&asset.id, index), &image)
}

/// One colour channel from 0 to 1 as a byte, clamped.
fn channel(c: f32) -> u8 {
    (c.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Whether a piece holding `have` vertices has no room for `new` more under `limit`.
fn is_full(have: usize, new: usize, limit: usize) -> bool {
    have + new > limit
}

/// A square patch of `colour`.
fn flat(colour: [f32; 3]) -> Image {
    let [r, g, b] = colour.map(channel);
    let rgba = [r, g, b, u8::MAX].repeat((FLAT_SIDE * FLAT_SIDE) as usize);
    // The side and the pixel count agree, so this cannot fail.
    let Ok(image) = Image::new(FLAT_SIDE, FLAT_SIDE, rgba) else {
        unreachable!()
    };
    image
}

/// `part` cut into pieces of at most `limit` vertices, as vertices and 16-bit indices.
fn chunks(part: &PlacedPart, limit: usize) -> Vec<(Vec<Vertex>, Vec<u16>)> {
    let mut out: Vec<(Vec<Vertex>, Vec<u16>)> = Vec::new();
    let mut seen: HashMap<u32, u16> = HashMap::new();
    for triangle in part.indices.chunks_exact(3) {
        // A triangle that would overflow the piece starts the next one.
        let new = triangle.iter().filter(|i| !seen.contains_key(i)).count();
        if out.is_empty()
            || out
                .last()
                .is_some_and(|(v, _)| is_full(v.len(), new, limit))
        {
            out.push((Vec::new(), Vec::new()));
            seen.clear();
        }
        let Some((vertices, indices)) = out.last_mut() else {
            unreachable!()
        };
        for &i in triangle {
            let at = *seen.entry(i).or_insert_with(|| {
                let i = i as usize;
                vertices.push(Vertex {
                    position: part.positions[i],
                    normal: part.normals[i],
                    uv: part.uvs[i],
                    tangent: TANGENT,
                });
                (vertices.len() - 1) as u16
            });
            indices.push(at);
        }
    }
    out
}

/// `part` as `.kn5` meshes with material `material`, each under `limit` vertices.
pub(super) fn part_meshes(part: &PlacedPart, material: i32, limit: usize) -> Vec<Mesh> {
    chunks(part, limit)
        .into_iter()
        .map(|(vertices, indices)| {
            let mut mesh = ground_mesh(vertices, indices, material);
            mesh.cast_shadows = true;
            mesh
        })
        .collect()
}

/// The meshes of `s`, standing with its base at `base_m`, as nodes in `kn5`.
fn item_nodes(
    kn5: &mut Kn5,
    asset: &CustomAsset,
    s: &Structure,
    base_m: f64,
    limit: usize,
) -> Vec<Node> {
    let prefix = custom_mesh_prefix(s);
    let mut nodes = Vec::new();
    for part in place(&asset.mesh, s, base_m) {
        let material = material_index(kn5, asset, part.material);
        for mesh in part_meshes(&part, material, limit) {
            nodes.push(Node::mesh(&format!("{prefix}{}", nodes.len() + 1), mesh));
        }
    }
    nodes
}

/// Adds every custom item of `structures` standing on `ground` to `kn5`, each mesh under
/// `limit` vertices. An item whose mesh is missing, or with no ground under it, is left out.
pub(super) fn add_custom(
    kn5: &mut Kn5,
    structures: &[Structure],
    assets: &[CustomAsset],
    ground: &SurfaceProbe,
    limit: usize,
) {
    let layers = |x: f64, z: f64| ground.heights_at(x, z);
    for s in structures
        .iter()
        .filter(|s| s.kind == StructureKind::Custom)
    {
        let asset = assets.iter().find(|a| Some(&a.id) == s.asset.as_ref());
        let (Some(asset), Some(base_m)) = (asset, s.base_height(&layers)) else {
            continue;
        };
        let nodes = item_nodes(kn5, asset, s, base_m, limit);
        kn5.root.children.extend(nodes);
    }
}

#[cfg(test)]
mod tests;
