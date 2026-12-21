//! Collects the triangles of a detailed wall's pieces and packs the pieces into meshes
//! under a vertex limit.

use crate::kn5::{Mesh, Vertex};
use crate::math::Vec3;
use crate::mesh::ground_mesh;

/// One piece of a wall (a post, a stack, a run of rail): vertices and the indices into them.
#[derive(Debug, Default, Clone)]
pub(super) struct Piece {
    /// The piece's vertices.
    pub vertices: Vec<Vertex>,
    /// Triangles as indices into `vertices`.
    pub indices: Vec<u16>,
}

/// A point of a piece: where it is, which way it faces and where the texture is at it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Corner {
    /// Position.
    pub at: Vec3,
    /// Texture position (u, v).
    pub uv: (f64, f64),
}

impl Piece {
    /// Adds a vertex and returns its index.
    pub fn vertex(&mut self, corner: Corner, normal: Vec3, tangent: Vec3) -> usize {
        self.vertices.push(Vertex {
            position: corner.at.to_f32(),
            normal: normal.to_f32(),
            uv: [corner.uv.0 as f32, corner.uv.1 as f32],
            tangent: tangent.to_f32(),
        });
        self.vertices.len() - 1
    }

    /// Adds the quad of `corners` (the first two one edge, the last two the opposite
    /// one), wound so its front faces along `normal`.
    pub fn quad(&mut self, corners: [Corner; 4], normal: Vec3, tangent: Vec3) {
        let [a, b, c, d] = corners.map(|k| self.vertex(k, normal, tangent));
        self.wind([a, b, c, d], normal);
    }

    /// Adds the triangle of `corners`, wound so its front faces along `normal`.
    pub fn triangle(&mut self, corners: [Corner; 3], normal: Vec3, tangent: Vec3) {
        let [a, b, c] = corners.map(|k| self.vertex(k, normal, tangent));
        let facing = (corners[2].at - corners[0].at).cross(corners[1].at - corners[0].at);
        let tri = if facing.dot(normal) >= 0.0 {
            [a, c, b]
        } else {
            [a, b, c]
        };
        self.indices.extend(tri.map(|i| i as u16));
    }

    /// Winds the two triangles of the quad `i` so they face along `normal`.
    fn wind(&mut self, i: [usize; 4], normal: Vec3) {
        let at = |k: usize| {
            let [x, y, z] = self.vertices[k].position.map(f64::from);
            Vec3::new(x, y, z)
        };
        // AC's front face: (p1 - p0) x (p2 - p0) points out of it.
        let facing = (at(i[2]) - at(i[0])).cross(at(i[1]) - at(i[0]));
        let tris = if facing.dot(normal) >= 0.0 {
            [i[0], i[2], i[1], i[2], i[3], i[1]]
        } else {
            [i[0], i[1], i[2], i[2], i[1], i[3]]
        };
        self.indices.extend(tris.map(|k| k as u16));
    }
}

/// `pieces` joined into meshes of `material`, each under `limit` vertices (a single
/// piece larger than that still gets a mesh of its own).
pub(super) fn pack(pieces: Vec<Piece>, material: i32, limit: usize) -> Vec<Mesh> {
    let mut meshes = Vec::new();
    let mut current = Piece::default();
    for piece in pieces {
        // Step 1: start a new mesh when this piece would not fit in the current one.
        if !current.vertices.is_empty() && current.vertices.len() + piece.vertices.len() > limit {
            meshes.push(finish(std::mem::take(&mut current), material));
        }
        // Step 2: append it, its indices moved past the vertices already there.
        let base = current.vertices.len();
        current.vertices.extend(piece.vertices);
        current.indices.extend(
            piece
                .indices
                .iter()
                .map(|i| (base + usize::from(*i)) as u16),
        );
    }
    if !current.vertices.is_empty() {
        meshes.push(finish(current, material));
    }
    meshes
}

/// The drawn mesh of `piece`.
fn finish(piece: Piece, material: i32) -> Mesh {
    let mut mesh = ground_mesh(piece.vertices, piece.indices, material);
    mesh.cast_shadows = true;
    mesh
}

#[cfg(test)]
mod tests;
