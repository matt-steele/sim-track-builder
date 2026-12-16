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

/// Side of a paint texture, pixels: enough for white's grain over [`PAINT_TILE_M`].
pub const PAINT_TEXTURE_SIDE: u32 = 64;
/// The texture kind AC writes for ordinary diffuse maps.
const TEXTURE_KIND: i32 = 1;
/// Name prefix of paint meshes: no physics id and no surface key, so AC draws them only.
pub const PAINT_MESH_PREFIX: &str = "MARKS";
/// Corners in a quad, and vertices a quad adds to a mesh.
const QUAD_CORNERS: usize = 4;
/// Metres per repeat of a paint texture, so grain keeps one size on a thin line and a
/// wide box alike.
pub const PAINT_TILE_M: f64 = 0.5;
/// Yellow paint, RGBA.
const YELLOW_RGBA: [u8; 4] = [235, 190, 20, 255];
/// White paint, RGBA.
const WHITE_RGBA: [u8; 4] = [235, 235, 230, 255];
/// How much darker, 0 to 255, a white paint grain can be than the paint: the bare
/// asphalt and aggregate showing through, as on a painted edge line.
const GRAIN_DEPTH: u32 = 90;
/// Share of white's pixels that carry a grain, as a numerator over [`GRAIN_OUT_OF`].
const GRAIN_SHARE: u32 = 3;
/// The denominator of [`GRAIN_SHARE`].
const GRAIN_OUT_OF: u32 = 10;
/// Multiplier of the hash that scatters the grain (a splitmix constant).
const GRAIN_HASH: u32 = 0x9E37_79B1;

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
    let pixels = (side * side) as usize;
    let rgba = match paint {
        Paint::Yellow => YELLOW_RGBA.repeat(pixels),
        Paint::White => (0..pixels as u32).flat_map(grainy_white).collect(),
    };
    Image::new(side, side, rgba).expect("paint images have at least one pixel")
}

/// White paint's pixel number `index`: the paint, or a darker grain of it where the
/// hash of its place says so. The same for every build, and it tiles because it only
/// depends on the pixel.
fn grainy_white(index: u32) -> [u8; 4] {
    // Step 1: scatter the index; most pixels keep the paint's own colour.
    let hash = index.wrapping_mul(GRAIN_HASH) ^ (index >> 7).wrapping_mul(GRAIN_HASH);
    let roll = (hash >> 16) % GRAIN_OUT_OF;
    if roll >= GRAIN_SHARE {
        return WHITE_RGBA;
    }
    // Step 2: a grain darkens by up to the grain depth, by another part of the hash.
    let dark = u8::try_from((hash >> 4) % GRAIN_DEPTH).unwrap_or(0);
    [
        WHITE_RGBA[0] - dark,
        WHITE_RGBA[1] - dark,
        WHITE_RGBA[2] - dark,
        WHITE_RGBA[3],
    ]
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
        // Texture coordinates count repeats of [`PAINT_TILE_M`] along the quad's two sides.
        let (u, v) = (
            ((corners[1] - corners[0]).length() / PAINT_TILE_M) as f32,
            ((corners[3] - corners[0]).length() / PAINT_TILE_M) as f32,
        );
        let uvs = [[0.0, 0.0], [u, 0.0], [u, v], [0.0, v]];
        for (position, uv) in corners.iter().zip(uvs) {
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
    // No paint adds nothing.
    if paint.is_empty() {
        return;
    }
    let first = i32::try_from(kn5.materials.len()).unwrap_or(i32::MAX);
    let (nodes, materials, textures) = paint_parts(paint, first, limit);
    kn5.root.children.extend(nodes);
    kn5.materials.extend(materials);
    kn5.textures.extend(textures);
}

#[cfg(test)]
mod tests;
