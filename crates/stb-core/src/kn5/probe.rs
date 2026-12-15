//! Vertical probes into a `.kn5` node tree's collision surfaces: the heights of the
//! road (or of any collision ground) directly above or below a point on the map.
//!
//! The exporter uses it to stand spawn dummies on the ground it has just built
//! (T-070), and `stb-validate` uses it for banking, pit crossover clearance,
//! ground gaps and spawn heights, so both read heights the same way.
//!
//! Collision meshes are named a physics number then a surface key (`1ROAD`,
//! `01GRASS3`), as AC reads them. Their triangles are placed in the world through
//! their parents' transforms and bucketed on a ground grid, so a probe only tests
//! the triangles near it.

use std::collections::HashMap;

use super::{IDENTITY, Kn5, Node, NodeKind};
use crate::math::Vec3;

/// Surface key of drivable road meshes.
const ROAD_KEY: &str = "ROAD";
/// AC treats any physical mesh with this anywhere in its name as a wall, not ground.
const WALL_KEY: &str = "WALL";
/// Side of a grid cell on the ground, metres. About a road's width, so each probe tests few triangles.
pub const CELL_M: f64 = 10.0;
/// Heights closer than this at one point are the same surface layer, metres.
const SAME_LAYER_M: f64 = 1e-3;
/// Slack for points on a triangle's edge, in barycentric units.
const EDGE_SLACK: f64 = 1e-9;
/// Values in a 4x4 matrix.
const MATRIX_LEN: usize = 16;
/// Side of a 4x4 matrix.
const MATRIX_SIDE: usize = 4;

/// A ground grid cell index: `(x, z)` divided by [`CELL_M`].
type Cell = (i64, i64);

/// Picks the nodes whose meshes (and their children's meshes) a surface holds, by name.
pub type MeshFilter = fn(&str) -> bool;

/// Whether `name` is a road collision mesh: digits, then `ROAD`.
#[must_use]
pub fn is_road_mesh(name: &str) -> bool {
    // AC reads the leading digits as the physics id, then the surface key.
    let rest = name.trim_start_matches(|c: char| c.is_ascii_digit());
    rest.len() < name.len() && rest.starts_with(ROAD_KEY)
}

/// Whether `name` is a ground collision mesh: a physics number above 0, then a surface key
/// that starts with a letter (`1ROAD`, `01GRASS3`). A visual mesh has no number or 0,
/// and a wall (`WALL` anywhere in the name, as AC reads it) is not ground.
#[must_use]
pub fn is_ground_mesh(name: &str) -> bool {
    // The leading digits are the physics id; all zeros means visual only.
    let rest = name.trim_start_matches(|c: char| c.is_ascii_digit());
    let id = &name[..name.len() - rest.len()];
    id.bytes().any(|b| b != b'0')
        && rest.starts_with(|c: char| c.is_ascii_alphabetic())
        && !rest.contains(WALL_KEY)
}

/// `a` then `b`, for row-major matrices with row vectors (as `.kn5` stores them).
#[must_use]
pub fn multiply(a: &[f32; MATRIX_LEN], b: &[f32; MATRIX_LEN]) -> [f32; MATRIX_LEN] {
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

/// Every triangle of some collision surfaces, ready for vertical probes.
#[derive(Debug, Default)]
pub struct SurfaceProbe {
    /// Triangles as three world points.
    triangles: Vec<[Vec3; 3]>,
    /// Triangle indices by the ground cells their bounding boxes touch.
    cells: HashMap<Cell, Vec<usize>>,
}

impl SurfaceProbe {
    /// The road surface ([`is_road_mesh`]) of every model in `kn5s`.
    #[must_use]
    pub fn road_from_kn5s<'a>(kn5s: impl IntoIterator<Item = &'a Kn5>) -> Self {
        Self::from_nodes(kn5s.into_iter().map(|k| &k.root), is_road_mesh)
    }

    /// Every collision surface ([`is_ground_mesh`]) of every model in `kn5s`.
    #[must_use]
    pub fn ground_from_kn5s<'a>(kn5s: impl IntoIterator<Item = &'a Kn5>) -> Self {
        Self::from_nodes(kn5s.into_iter().map(|k| &k.root), is_ground_mesh)
    }

    /// The triangles of the meshes `wanted` picks under each of `roots`, each root
    /// placed at the world origin (its own transform applies to its children).
    #[must_use]
    pub fn from_nodes<'a>(roots: impl IntoIterator<Item = &'a Node>, wanted: MeshFilter) -> Self {
        // Collect the triangles, then bucket each one by its ground box.
        let mut probe = Self::default();
        for root in roots {
            collect(root, &IDENTITY, wanted, false, &mut probe.triangles);
        }
        for (index, tri) in probe.triangles.iter().enumerate() {
            let (lo, hi) = (cell_of(min_xz(tri)), cell_of(max_xz(tri)));
            for cx in lo.0..=hi.0 {
                for cz in lo.1..=hi.1 {
                    probe.cells.entry((cx, cz)).or_default().push(index);
                }
            }
        }
        probe
    }

    /// Whether there are no triangles.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }

    /// Every triangle, as three world points.
    #[must_use]
    pub fn triangles(&self) -> &[[Vec3; 3]] {
        &self.triangles
    }

    /// Heights of every surface directly above or below ground point `x`, `z`, lowest
    /// first, metres.
    #[must_use]
    pub fn heights_at(&self, x: f64, z: f64) -> Vec<f64> {
        // Only the triangles bucketed in this point's cell can contain it.
        let Some(candidates) = self.cells.get(&cell_of((x, z))) else {
            return Vec::new();
        };
        let mut heights: Vec<f64> = candidates
            .iter()
            .filter_map(|&i| height_in(&self.triangles[i], x, z))
            .collect();
        // A point on an edge shared by two triangles is one layer, not two.
        heights.sort_by(f64::total_cmp);
        heights.dedup_by(|a, b| (*a - *b).abs() < SAME_LAYER_M);
        heights
    }

    /// The height of the surface nearest `point` straight above or below it, metres;
    /// `None` when no surface is above or below. With layers (a bridge over a road) this
    /// is the one the point is closest to in height.
    #[must_use]
    pub fn nearest_height(&self, point: Vec3) -> Option<f64> {
        self.heights_at(point.x, point.z)
            .into_iter()
            .min_by(|a, b| (a - point.y).abs().total_cmp(&(b - point.y).abs()))
    }
}

/// Adds the world triangles of the meshes `wanted` picks under `node` (with parent
/// transform `parent`). `picked` is set once an ancestor is picked, so meshes grouped
/// under a `1ROAD` dummy count too.
fn collect(
    node: &Node,
    parent: &[f32; MATRIX_LEN],
    wanted: MeshFilter,
    picked: bool,
    out: &mut Vec<[Vec3; 3]>,
) {
    // Dummies add their transform; picked meshes add their triangles.
    let picked = picked || wanted(&node.name);
    let world = match &node.kind {
        NodeKind::Dummy { matrix } => multiply(matrix, parent),
        NodeKind::Mesh(mesh) => {
            if picked {
                let points: Vec<Vec3> = mesh
                    .vertices
                    .iter()
                    .map(|v| transform(v.position, parent))
                    .collect();
                for tri in mesh.indices.chunks_exact(3) {
                    let corner = |k: usize| points.get(usize::from(tri[k])).copied();
                    if let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) {
                        out.push([a, b, c]);
                    }
                }
            }
            *parent
        }
    };
    for child in &node.children {
        collect(child, &world, wanted, picked, out);
    }
}

/// Point `p` moved by row-major matrix `m` (row vector times matrix).
fn transform(p: [f32; 3], m: &[f32; MATRIX_LEN]) -> Vec3 {
    // x' = x m0 + y m4 + z m8 + m12, and so on for y and z.
    let axis = |c: usize| f64::from(p[0] * m[c] + p[1] * m[4 + c] + p[2] * m[8 + c] + m[12 + c]);
    Vec3::new(axis(0), axis(1), axis(2))
}

/// The cell holding ground point `(x, z)`.
fn cell_of((x, z): (f64, f64)) -> Cell {
    ((x / CELL_M).floor() as i64, (z / CELL_M).floor() as i64)
}

/// The smallest X and Z of a triangle.
fn min_xz(t: &[Vec3; 3]) -> (f64, f64) {
    (
        t[0].x.min(t[1].x).min(t[2].x),
        t[0].z.min(t[1].z).min(t[2].z),
    )
}

/// The largest X and Z of a triangle.
fn max_xz(t: &[Vec3; 3]) -> (f64, f64) {
    (
        t[0].x.max(t[1].x).max(t[2].x),
        t[0].z.max(t[1].z).max(t[2].z),
    )
}

/// The triangle's height at ground point `x`, `z`, or `None` when the point is
/// outside it on the ground or the triangle is vertical.
fn height_in(tri: &[Vec3; 3], px: f64, pz: f64) -> Option<f64> {
    // Barycentric coordinates in the ground plane.
    let [p0, p1, p2] = *tri;
    let det = (p1.z - p2.z) * (p0.x - p2.x) + (p2.x - p1.x) * (p0.z - p2.z);
    if det.abs() < f64::EPSILON {
        return None;
    }
    let w0 = ((p1.z - p2.z) * (px - p2.x) + (p2.x - p1.x) * (pz - p2.z)) / det;
    let w1 = ((p2.z - p0.z) * (px - p2.x) + (p0.x - p2.x) * (pz - p2.z)) / det;
    let w2 = 1.0 - w0 - w1;
    let inside = [w0, w1, w2].iter().all(|w| *w >= -EDGE_SLACK);
    inside.then_some(w0 * p0.y + w1 * p1.y + w2 * p2.y)
}

#[cfg(test)]
mod tests;
