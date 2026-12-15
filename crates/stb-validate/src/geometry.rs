//! Geometry the placement checks share: world positions of `.kn5` dummies and
//! distances from points to an AI line, measured on the ground (X and Z).

use stb_core::acdata::AiPoint;
use stb_core::kn5::{IDENTITY, Node, NodeKind};
use stb_core::math::Vec3;

/// Values in a 4x4 matrix.
const MATRIX_LEN: usize = 16;
/// Side of a 4x4 matrix.
const MATRIX_SIDE: usize = 4;
/// Offset of the forward (Z) axis row in a row-major matrix.
const FORWARD_ROW: usize = 8;
/// Offset of the translation row in a row-major matrix.
const TRANSLATION_ROW: usize = 12;

/// A dummy node placed in the world.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    /// The node name, such as `AC_START_0`.
    pub name: String,
    /// World position, metres.
    pub position: Vec3,
    /// World forward (Z) axis; for grid slots and pits, the way the car faces.
    pub forward: Vec3,
}

/// `a` then `b`, for row-major matrices with row vectors (as `.kn5` stores them).
pub(crate) fn multiply(a: &[f32; MATRIX_LEN], b: &[f32; MATRIX_LEN]) -> [f32; MATRIX_LEN] {
    let mut out = [0.0; MATRIX_LEN];
    for row in 0..MATRIX_SIDE {
        for col in 0..MATRIX_SIDE {
            out[row * MATRIX_SIDE + col] = (0..MATRIX_SIDE)
                .map(|k| a[row * MATRIX_SIDE + k] * b[k * MATRIX_SIDE + col])
                .sum();
        }
    }
    out
}

/// Three matrix values from `offset` as a vector.
fn row(m: &[f32; MATRIX_LEN], offset: usize) -> Vec3 {
    Vec3::new(
        f64::from(m[offset]),
        f64::from(m[offset + 1]),
        f64::from(m[offset + 2]),
    )
}

/// Every dummy in the tree with its world transform, composing parents' matrices.
#[must_use]
pub fn placed_dummies(root: &Node) -> Vec<Placed> {
    // Depth first with an explicit stack of (node, parent's world matrix).
    let mut out = Vec::new();
    let mut stack = vec![(root, IDENTITY)];
    while let Some((node, parent)) = stack.pop() {
        let world = match &node.kind {
            NodeKind::Dummy { matrix } => {
                let world = multiply(matrix, &parent);
                out.push(Placed {
                    name: node.name.clone(),
                    position: row(&world, TRANSLATION_ROW),
                    forward: row(&world, FORWARD_ROW),
                });
                world
            }
            // Meshes carry no transform of their own.
            NodeKind::Mesh(_) => parent,
        };
        stack.extend(node.children.iter().map(|c| (c, world)));
    }
    out
}

/// Distance between two points on the ground, ignoring height.
#[must_use]
pub fn ground_distance(a: Vec3, b: Vec3) -> f64 {
    (a.x - b.x).hypot(a.z - b.z)
}

/// The line point nearest `p` on the ground, as `(index, distance)`; `None` for an empty line.
#[must_use]
pub fn nearest(line: &[AiPoint], p: Vec3) -> Option<(usize, f64)> {
    line.iter()
        .enumerate()
        .map(|(i, q)| (i, ground_distance(q.position, p)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Whether ground segments `a`-`b` and `c`-`d` cross (touching counts).
fn segments_cross(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> bool {
    // Signed areas say which side of each segment the other's ends lie on.
    let side = |p: Vec3, q: Vec3, r: Vec3| (q.x - p.x) * (r.z - p.z) - (q.z - p.z) * (r.x - p.x);
    let (d1, d2) = (side(c, d, a), side(c, d, b));
    let (d3, d4) = (side(a, b, c), side(a, b, d));
    if d1 == 0.0 && d2 == 0.0 {
        // Collinear: they cross only if their extents overlap on both axes.
        let overlap = |p: f64, q: f64, r: f64, s: f64| p.min(q) <= r.max(s) && r.min(s) <= p.max(q);
        return overlap(a.x, b.x, c.x, d.x) && overlap(a.z, b.z, c.z, d.z);
    }
    d1 * d2 <= 0.0 && d3 * d4 <= 0.0
}

/// Whether the ground segment `a`-`b` crosses the line; `closed` joins its last point to its first.
#[must_use]
pub fn crosses_line(start: Vec3, end: Vec3, line: &[AiPoint], closed: bool) -> bool {
    let count = line.len();
    let segments = if closed {
        count
    } else {
        count.saturating_sub(1)
    };
    (0..segments).any(|i| {
        let (from, to) = (line[i].position, line[(i + 1) % count].position);
        segments_cross(start, end, from, to)
    })
}

#[cfg(test)]
mod tests;
