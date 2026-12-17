//! Meshes for a [`Beam`]: four long faces and two end caps, each face with its own
//! vertices and normal so edges stay sharp, cut into meshes under a vertex limit.

use super::Beam;
use crate::kn5::{Mesh, Vertex};
use crate::math::Vec3;
use crate::mesh::ground_mesh;

/// Metres of beam per texture repeat, along it and across it.
pub const BEAM_TILE_M: f64 = 2.0;
/// Vertices each step along a beam adds: four faces of four.
const STEP_VERTICES: usize = 16;
/// Vertices of the two end caps.
const CAP_VERTICES: usize = 8;

/// A quad's corners: `a0`, `a1` across the start, `b0`, `b1` across the end.
struct Face {
    /// The start edge's two corners.
    a: [Vec3; 2],
    /// The end edge's two corners.
    b: [Vec3; 2],
    /// Distance along the beam at the start edge, metres.
    from_m: f64,
    /// Distance along the beam at the end edge, metres.
    to_m: f64,
}

/// The mean of `points`.
fn centre(points: &[Vec3]) -> Vec3 {
    let sum = points.iter().fold(Vec3::new(0.0, 0.0, 0.0), |s, p| s + *p);
    sum * (1.0 / points.len() as f64)
}

/// Adds `face` to the mesh, facing away from `inside`, a point inside the box.
fn push_face(face: &Face, inside: Vec3, vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>) {
    let [a0, a1] = face.a;
    let [b0, b1] = face.b;
    // The normal faces away from the inside, wherever the corners are listed from.
    let mut normal = (a1 - a0).cross(b0 - a0).normalized();
    if normal.dot(centre(&[a0, a1, b0, b1]) - inside) < 0.0 {
        normal = normal * -1.0;
    }
    let tangent = (a1 - a0).normalized();
    let across = (a1 - a0).length() / BEAM_TILE_M;
    let first = vertices.len();
    for (p, u, v) in [
        (a0, face.from_m, 0.0),
        (a1, face.from_m, across),
        (b0, face.to_m, 0.0),
        (b1, face.to_m, across),
    ] {
        vertices.push(Vertex {
            position: p.to_f32(),
            normal: normal.to_f32(),
            uv: [(u / BEAM_TILE_M) as f32, v as f32],
            tangent: tangent.to_f32(),
        });
    }
    // AC's front face: (p1 - p0) x (p2 - p0) points out of it.
    let facing = (b0 - a0).cross(a1 - a0).dot(normal) >= 0.0;
    let order = if facing {
        [0, 2, 1, 2, 3, 1]
    } else {
        [0, 1, 2, 2, 1, 3]
    };
    indices.extend(order.map(|i| (first + i) as u16));
}

/// The meshes of `beam`, using material `material`, each under `limit` vertices.
/// Fewer than two sections make no beam.
#[must_use]
pub fn beam_meshes(beam: &Beam, material: i32, limit: usize) -> Vec<Mesh> {
    let sections = &beam.sections;
    if sections.len() < 2 {
        return Vec::new();
    }
    // Distance along the beam at each section, by its top-left corner.
    let mut along = vec![0.0];
    for pair in sections.windows(2) {
        along.push(along[along.len() - 1] + (pair[1][0] - pair[0][0]).length());
    }
    let steps = (limit.saturating_sub(CAP_VERTICES) / STEP_VERTICES).max(1);
    let last = sections.len() - 1;
    let mut meshes = Vec::new();
    let mut first = 0;
    while first < last {
        let end = (first + steps).min(last);
        let (mut vertices, mut indices) = (Vec::new(), Vec::new());
        for k in first..end {
            let (s, t) = (&sections[k], &sections[k + 1]);
            let inside = centre(&[s[0], s[1], s[2], s[3], t[0], t[1], t[2], t[3]]);
            // Each long face joins two neighbouring corners of both sections.
            for c in 0..4 {
                let n = (c + 1) % 4;
                let face = Face {
                    a: [s[c], s[n]],
                    b: [t[c], t[n]],
                    from_m: along[k],
                    to_m: along[k + 1],
                };
                push_face(&face, inside, &mut vertices, &mut indices);
            }
        }
        // Caps close the beam's two real ends.
        for (at, next, edge) in [(0, 1, first == 0), (last, last - 1, end == last)] {
            if edge {
                cap(
                    &sections[at],
                    &sections[next],
                    along[at],
                    &mut vertices,
                    &mut indices,
                );
            }
        }
        let mut mesh = ground_mesh(vertices, indices, material);
        mesh.cast_shadows = true;
        meshes.push(mesh);
        first = end;
    }
    meshes
}

/// Closes the beam's end at `section`, facing away from its neighbour `next`.
fn cap(
    section: &[Vec3; 4],
    next: &[Vec3; 4],
    at_m: f64,
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u16>,
) {
    // A cap is a face with both its edges on the same section: top and bottom edges.
    let face = Face {
        a: [section[0], section[1]],
        b: [section[3], section[2]],
        from_m: at_m,
        to_m: at_m,
    };
    push_face(&face, centre(next), vertices, indices);
}

#[cfg(test)]
mod tests;
