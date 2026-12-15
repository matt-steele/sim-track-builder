//! The pit lane's paint in the `.kn5` (T-136): the hot pit lane line, the secondary lane
//! line and the pit box outlines as thin, visual-only meshes lying just above the pit
//! lane, one material and texture per colour used.
//!
//! The meshes carry no surface key and no physics id (`MARKS1`, no leading digits), which
//! AC reads as visual only: a car drives over them as over the lane beneath, and paint
//! never takes part in collision or in `surfaces.ini`.

use super::material::{MaterialLook, ROAD_LOOK, material};
use crate::kn5::{Kn5, Material, Mesh, Node, Texture, Vertex};
use crate::math::Vec3;
use crate::mesh::ground_mesh;
use crate::pit::{Paint, PaintQuad, PitPaint};
use crate::texture::{Image, encode_dds};

/// Side of a paint texture, pixels: a solid colour needs no more.
pub const PAINT_TEXTURE_SIDE: u32 = 16;
/// The texture kind AC writes for ordinary diffuse maps.
const TEXTURE_KIND: i32 = 1;
/// Name prefix of paint meshes: no physics id and no surface key, so AC draws them only.
pub const PAINT_MESH_PREFIX: &str = "MARKS";
/// Corners in a quad, and vertices a quad adds to a mesh.
const QUAD_CORNERS: usize = 4;
/// The corners of a quad as texture coordinates; paint is a solid colour.
const QUAD_UVS: [[f32; 2]; QUAD_CORNERS] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
/// Yellow paint, RGBA.
const YELLOW_RGBA: [u8; 4] = [235, 190, 20, 255];
/// White paint, RGBA.
const WHITE_RGBA: [u8; 4] = [235, 235, 230, 255];

/// The texture file name of `paint`'s material (`paint_yellow.dds`).
#[must_use]
pub fn paint_texture_name(paint: Paint) -> String {
    format!("paint_{}.dds", paint.name())
}

/// The solid-colour image of `paint`, `side` pixels square.
///
/// # Panics
/// If `side` is zero: an image needs at least one pixel.
#[must_use]
pub fn paint_image(paint: Paint, side: u32) -> Image {
    let rgba = match paint {
        Paint::Yellow => YELLOW_RGBA,
        Paint::White => WHITE_RGBA,
    };
    let pixels = (side * side) as usize;
    Image::new(side, side, rgba.repeat(pixels)).expect("paint images have at least one pixel")
}

/// The `.kn5` material for `paint`, sampling its texture. The 3D preview reads the same
/// material, so what it draws matches the export.
#[must_use]
pub fn paint_material(paint: Paint) -> Material {
    // Matte, like the road's asphalt but without its shine.
    let look = MaterialLook {
        name: "paint",
        specular: 0.0,
        ..ROAD_LOOK
    };
    let mut m = material(&look, Some(&paint_texture_name(paint)));
    m.name = format!("paint_{}", paint.name());
    m
}

/// A vertex of a paint quad at `position`, facing up.
fn vertex(position: Vec3, uv: [f32; 2], tangent: Vec3) -> Vertex {
    Vertex {
        position: position.to_f32(),
        normal: crate::math::UP.to_f32(),
        uv,
        tangent: tangent.to_f32(),
    }
}

/// The corners of `quad` in an order that faces up, as `.kn5` front faces do: (a, c, b)
/// of a road's strip is counter-clockwise seen from below, so its triangle's normal
/// points up. Paint quads come in either order, so flip those that face down.
fn facing_up(quad: &PaintQuad) -> PaintQuad {
    let normal = (quad[1] - quad[0]).cross(quad[2] - quad[0]);
    if normal.y >= 0.0 {
        *quad
    } else {
        [quad[3], quad[2], quad[1], quad[0]]
    }
}

/// One mesh holding `quads`, in `material`, as two triangles each.
fn quads_mesh(quads: &[PaintQuad], material: i32) -> Mesh {
    let mut vertices = Vec::with_capacity(quads.len() * QUAD_CORNERS);
    let mut indices = Vec::with_capacity(quads.len() * 6);
    for quad in quads {
        let corners = facing_up(quad);
        let base = u16::try_from(vertices.len()).unwrap_or(u16::MAX);
        let tangent = (corners[1] - corners[0]).normalized();
        for (position, uv) in corners.iter().zip(QUAD_UVS) {
            vertices.push(vertex(*position, uv, tangent));
        }
        indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    ground_mesh(vertices, indices, material)
}

/// `quads` as meshes in `material`, each under `limit` vertices.
fn colour_meshes(quads: &[PaintQuad], material: i32, limit: usize) -> Vec<Mesh> {
    quads
        .chunks((limit / QUAD_CORNERS).max(1))
        .map(|chunk| quads_mesh(chunk, material))
        .collect()
}

/// Every mesh of `paint` with its colour, each under `limit` vertices, in material 0: the
/// meshes the export writes, for the 3D preview to draw with its own materials.
#[must_use]
pub fn paint_meshes(paint: &PitPaint, limit: usize) -> Vec<(Paint, Mesh)> {
    Paint::ALL
        .into_iter()
        .flat_map(|colour| {
            colour_meshes(paint.of(colour), 0, limit)
                .into_iter()
                .map(move |mesh| (colour, mesh))
        })
        .collect()
}

/// The paint meshes for `paint`, as nodes named `MARKS<n>`, in materials numbered from
/// `first_material` in [`Paint::ALL`] order (only the colours used count), each mesh
/// under `limit` vertices; with the materials and textures to append.
pub(super) fn paint_parts(
    paint: &PitPaint,
    first_material: i32,
    limit: usize,
) -> (Vec<Node>, Vec<Material>, Vec<Texture>) {
    let (mut nodes, mut materials, mut textures) = (Vec::new(), Vec::new(), Vec::new());
    let mut number = 0;
    for colour in Paint::ALL {
        let quads = paint.of(colour);
        if quads.is_empty() {
            continue;
        }
        let index = first_material + i32::try_from(materials.len()).unwrap_or(0);
        materials.push(paint_material(colour));
        textures.push(Texture {
            kind: TEXTURE_KIND,
            name: paint_texture_name(colour),
            data: encode_dds(&paint_image(colour, PAINT_TEXTURE_SIDE)),
        });
        for mesh in colour_meshes(quads, index, limit) {
            number += 1;
            nodes.push(Node::mesh(&format!("{PAINT_MESH_PREFIX}{number}"), mesh));
        }
    }
    (nodes, materials, textures)
}

/// Adds `paint` to `kn5`: its meshes under the root and its materials and textures after
/// the scene's own, each mesh under `limit` vertices.
pub(super) fn add_paint(kn5: &mut Kn5, paint: &PitPaint, limit: usize) {
    let first = i32::try_from(kn5.materials.len()).unwrap_or(i32::MAX);
    let (nodes, materials, textures) = paint_parts(paint, first, limit);
    kn5.root.children.extend(nodes);
    kn5.materials.extend(materials);
    kn5.textures.extend(textures);
}

#[cfg(test)]
mod tests;
