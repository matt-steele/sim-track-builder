//! The panel a hoarding or banner shows a picture on (T-277): its one box as six quads
//! of its own, each with texture coordinates 0 to 1, so the picture fills the front and
//! the back (each the right way round for someone looking at it) and stretches to the
//! thin edges.

use super::{Structure, parts::panel_box};
use crate::scenery::custom::PlacedPart;

/// One face of the box: its four corners (u, v, y) going round, its outward normal in
/// the item's frame and which way the picture runs along it.
struct Face {
    /// Corners, top-left first as seen from outside.
    corners: [[f64; 3]; 4],
    /// Outward normal (u, v, y).
    normal: [f64; 3],
}

/// The six faces of the box with extents `u`, `v` and `y`.
fn faces(u: (f64, f64), v: (f64, f64), y: (f64, f64)) -> [Face; 6] {
    let (u0, u1, v0, v1, y0, y1) = (u.0, u.1, v.0, v.1, y.0, y.1);
    // Seen from outside, the front (-v) has +u to the left, the back (+v) to the right.
    [
        Face {
            corners: [[u1, v0, y1], [u0, v0, y1], [u0, v0, y0], [u1, v0, y0]],
            normal: [0.0, -1.0, 0.0],
        },
        Face {
            corners: [[u0, v1, y1], [u1, v1, y1], [u1, v1, y0], [u0, v1, y0]],
            normal: [0.0, 1.0, 0.0],
        },
        Face {
            corners: [[u0, v0, y1], [u0, v1, y1], [u0, v1, y0], [u0, v0, y0]],
            normal: [-1.0, 0.0, 0.0],
        },
        Face {
            corners: [[u1, v1, y1], [u1, v0, y1], [u1, v0, y0], [u1, v1, y0]],
            normal: [1.0, 0.0, 0.0],
        },
        Face {
            corners: [[u0, v0, y1], [u1, v0, y1], [u1, v1, y1], [u0, v1, y1]],
            normal: [0.0, 0.0, 1.0],
        },
        Face {
            corners: [[u0, v1, y0], [u1, v1, y0], [u1, v0, y0], [u0, v0, y0]],
            normal: [0.0, 0.0, -1.0],
        },
    ]
}

/// The texture coordinates of the four corners, top-left first.
const CORNER_UVS: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

/// `s`'s picture panel standing with its base at `base_m`, in world space, with the
/// triangles counter-clockwise seen from outside. `None` for an item with no box.
#[must_use]
pub fn sign_panel(s: &Structure, base_m: f64) -> Option<PlacedPart> {
    let b = panel_box(s)?;
    let (sin, cos) = s.rotation_deg.to_radians().sin_cos();
    let mut part = PlacedPart {
        material: 0,
        positions: Vec::new(),
        normals: Vec::new(),
        uvs: Vec::new(),
        indices: Vec::new(),
    };
    for face in faces(b.u, b.v, b.y) {
        let first = part.positions.len() as u32;
        for (corner, uv) in face.corners.iter().zip(CORNER_UVS) {
            let (x, z) = s.to_world(corner[0], corner[1]);
            part.positions
                .push([x as f32, (base_m + corner[2]) as f32, z as f32]);
            let [nu, nv, ny] = face.normal;
            part.normals.push([
                (nu * cos - nv * sin) as f32,
                ny as f32,
                (nu * sin + nv * cos) as f32,
            ]);
            part.uvs.push(uv);
        }
        part.indices.extend(
            wound(
                &part.positions[first as usize..],
                &part.normals[first as usize],
            )
            .map(|i| first + i),
        );
    }
    Some(part)
}

/// Two triangles over a quad's four `positions`, ordered counter-clockwise about `normal`.
fn wound(positions: &[[f32; 3]], normal: &[f32; 3]) -> [u32; 6] {
    let edge = |a: usize, b: usize| {
        std::array::from_fn::<f32, 3, _>(|i| positions[b][i] - positions[a][i])
    };
    let (e1, e2) = (edge(0, 1), edge(0, 2));
    let cross = [
        e1[1] * e2[2] - e1[2] * e2[1],
        e1[2] * e2[0] - e1[0] * e2[2],
        e1[0] * e2[1] - e1[1] * e2[0],
    ];
    let along: f32 = cross.iter().zip(normal).map(|(c, n)| c * n).sum();
    if along >= 0.0 {
        [0, 1, 2, 0, 2, 3]
    } else {
        [0, 2, 1, 0, 3, 2]
    }
}

#[cfg(test)]
mod tests;
