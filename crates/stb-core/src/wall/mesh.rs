//! A wall's meshes: its road-facing face, top, far face and two end caps, standing
//! on the ground under each cross-section and cut into meshes under a vertex limit.
//!
//! Each face has its own vertices with the face's normal, so edges stay sharp. The
//! foot is sunk a little below the lower side of the ground, so no gap shows where
//! the ground slopes across the wall.

use super::look::WallLook;
use super::path::WallSection;
use crate::kn5::{Mesh, Vertex};
use crate::math::Vec3;
use crate::mesh::ground_mesh;

/// How far the wall's foot goes below the ground, metres.
pub const WALL_SINK_M: f64 = 0.3;
/// Metres of wall per texture repeat, along it and up it, for kinds without their own.
pub const WALL_TILE_M: f64 = super::spec::DEFAULT_TILE_M;
/// Share of a banded texture's height the side faces use (the top face uses the rest).
const BAND_SHARE: f64 = 0.5;
/// Vertices each cross-section adds: two per face for three faces.
const VERTICES_PER_SECTION: usize = 6;
/// Vertices of the two end caps.
const CAP_VERTICES: usize = 8;
/// Straight up.
const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

/// How a wall kind's texture lies on its faces.
#[derive(Debug, Clone, Copy)]
struct UvMap {
    /// Metres per repeat along the wall (and up it, when not banded).
    tile_m: f64,
    /// Whether the texture's top half is the sides and its bottom half the top face.
    banded: bool,
}

impl UvMap {
    /// The mapping of `look`'s texture.
    fn of(look: WallLook) -> Self {
        Self {
            tile_m: look.tile_m(),
            banded: look.banded(),
        }
    }

    /// Texture v of a side face point `drop_m` below the top of a face `full_m` tall.
    fn side_v(self, drop_m: f64, full_m: f64) -> f64 {
        if self.banded {
            BAND_SHARE * drop_m / full_m
        } else {
            drop_m / self.tile_m
        }
    }

    /// Texture v of a top face point `across_m` from its far edge, on a top `width_m` wide.
    fn top_v(self, across_m: f64, width_m: f64) -> f64 {
        if self.banded {
            BAND_SHARE + (1.0 - BAND_SHARE) * across_m / width_m
        } else {
            across_m / self.tile_m
        }
    }
}

/// One cross-section stood on the ground: its four corners.
#[derive(Debug, Clone, Copy)]
struct Corners {
    /// Foot and top of the road-facing face.
    near: (Vec3, Vec3),
    /// Foot and top of the far face.
    far: (Vec3, Vec3),
    /// Distance along the wall, metres.
    along_m: f64,
}

/// `section` stood on the ground (`ground` gives the ground's height under a point),
/// `height_m` tall above the higher side.
fn stand(section: &WallSection, height_m: f64, ground: &dyn Fn(Vec3) -> f64) -> Corners {
    let (near_y, far_y) = (ground(section.near), ground(section.far));
    let foot = near_y.min(far_y) - WALL_SINK_M;
    let top = near_y.max(far_y) + height_m;
    let at = |p: Vec3, y: f64| Vec3::new(p.x, y, p.z);
    Corners {
        near: (at(section.near, foot), at(section.near, top)),
        far: (at(section.far, foot), at(section.far, top)),
        along_m: section.along_m,
    }
}

/// The level unit vector from the far face towards the road at `c`.
fn inward(c: &Corners) -> Vec3 {
    let d = c.near.0 - c.far.0;
    Vec3::new(d.x, 0.0, d.z).normalized()
}

/// A vertex at `p` with `normal`, texture position `uv` and `tangent`.
fn vertex(p: Vec3, normal: Vec3, uv: (f64, f64), tangent: Vec3) -> Vertex {
    Vertex {
        position: p.to_f32(),
        normal: normal.to_f32(),
        uv: [uv.0 as f32, uv.1 as f32],
        tangent: tangent.to_f32(),
    }
}

/// A vertex's position, or any of its `[f32; 3]` vectors, as a [`Vec3`].
fn vec3(v: [f32; 3]) -> Vec3 {
    Vec3::new(f64::from(v[0]), f64::from(v[1]), f64::from(v[2]))
}

/// Adds two triangles for the quad `corners` (indices: the first two one row, the
/// last two the next), wound so their front faces along `normal`.
fn quad(vertices: &[Vertex], indices: &mut Vec<u16>, corners: [usize; 4], normal: Vec3) {
    let [first, second, third, fourth] = corners;
    let at = |i: usize| vec3(vertices[i].position);
    // AC's front face: (p1 - p0) × (p2 - p0) points out of it.
    let facing = (at(third) - at(first)).cross(at(second) - at(first));
    let tris = if facing.dot(normal) >= 0.0 {
        [first, third, second, third, fourth, second]
    } else {
        [first, second, third, third, second, fourth]
    };
    indices.extend(tris.map(|i| i as u16));
}

/// The three long faces for `corners`: per face, each section's two vertices.
fn faces(map: UvMap, corners: &[Corners], vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>) {
    for face in 0..3 {
        let first = vertices.len();
        for c in corners {
            let (n, along) = (inward(c), c.along_m / map.tile_m);
            let tangent = n.cross(UP);
            let side = c.near.1.y - c.near.0.y;
            let width = (c.near.1 - c.far.1).length();
            // Each face: its two edges and the texture's v at each, measured down
            // from the top (sides) or across from the far edge (top).
            let (p, q, normal, v) = match face {
                0 => (c.near.1, c.near.0, n, (0.0, map.side_v(side, side))),
                1 => (
                    c.far.1,
                    c.near.1,
                    UP,
                    (map.top_v(0.0, width), map.top_v(width, width)),
                ),
                _ => (c.far.1, c.far.0, n * -1.0, (0.0, map.side_v(side, side))),
            };
            vertices.push(vertex(p, normal, (along, v.0), tangent));
            vertices.push(vertex(q, normal, (along, v.1), tangent));
        }
        for k in 0..corners.len() - 1 {
            let a = first + 2 * k;
            let normal = vec3(vertices[a].normal);
            quad(vertices, indices, [a, a + 1, a + 2, a + 3], normal);
        }
    }
}

/// An end cap over `c`, facing `outward` (away from the wall).
fn cap(map: UvMap, c: &Corners, outward: Vec3, vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>) {
    let first = vertices.len();
    let tangent = inward(c);
    let width = (c.near.0 - c.far.0).length() / map.tile_m;
    let full = c.near.1.y - c.near.0.y;
    let height = map.side_v(full, full);
    vertices.push(vertex(c.near.1, outward, (0.0, 0.0), tangent));
    vertices.push(vertex(c.near.0, outward, (0.0, height), tangent));
    vertices.push(vertex(c.far.1, outward, (width, 0.0), tangent));
    vertices.push(vertex(c.far.0, outward, (width, height), tangent));
    quad(
        vertices,
        indices,
        [first, first + 1, first + 2, first + 3],
        outward,
    );
}

/// The meshes of a wall drawn as `look` (a [`WallKind`](super::WallKind) stands for its
/// own look) over `sections`, `height_m` tall, standing on the ground
/// that `ground` gives, using material `material`, each under `limit` vertices.
/// Fewer than two sections make no wall.
#[must_use]
pub fn wall_meshes(
    look: impl Into<WallLook>,
    sections: &[WallSection],
    height_m: f64,
    ground: &dyn Fn(Vec3) -> f64,
    material: i32,
    limit: usize,
) -> Vec<Mesh> {
    if sections.len() < 2 {
        return Vec::new();
    }
    let map = UvMap::of(look.into());
    let corners: Vec<Corners> = sections
        .iter()
        .map(|s| stand(s, height_m, ground))
        .collect();
    // Neighbouring chunks share their joining section, so each holds `per - 1` steps.
    let per = ((limit.saturating_sub(CAP_VERTICES)) / VERTICES_PER_SECTION).max(2);
    let mut meshes = Vec::new();
    let mut first = 0;
    while first < corners.len() - 1 {
        let last = (first + per - 1).min(corners.len() - 1);
        let chunk = &corners[first..=last];
        let (mut vertices, mut indices) = (Vec::new(), Vec::new());
        faces(map, chunk, &mut vertices, &mut indices);
        // Caps only at the wall's real ends.
        if first == 0 {
            let back = chunk[0].near.0 - chunk[1].near.0;
            cap(
                map,
                &chunk[0],
                Vec3::new(back.x, 0.0, back.z).normalized(),
                &mut vertices,
                &mut indices,
            );
        }
        if last == corners.len() - 1 {
            let k = chunk.len() - 1;
            let ahead = chunk[k].near.0 - chunk[k - 1].near.0;
            cap(
                map,
                &chunk[k],
                Vec3::new(ahead.x, 0.0, ahead.z).normalized(),
                &mut vertices,
                &mut indices,
            );
        }
        let mut mesh = ground_mesh(vertices, indices, material);
        mesh.cast_shadows = true;
        meshes.push(mesh);
        first = last;
    }
    meshes
}

#[cfg(test)]
mod tests;
