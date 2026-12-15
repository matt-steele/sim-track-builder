//! The drivable road surface read back from a track's `.kn5` files, for checks
//! that need heights under a point: banking (twist) and pit crossover clearance.
//! The same structure also holds every collision surface (road, runoff, grass,
//! land), for the ground gap check.
//!
//! Road meshes are the collision meshes whose name is a physics number then
//! `ROAD` (`1ROAD`, `01ROAD3`), as AC reads them. Their triangles are placed in
//! the world through their parents' transforms and bucketed on a ground grid, so
//! a vertical probe only tests the triangles near it.

use std::collections::HashMap;

use stb_core::kn5::{IDENTITY, Kn5, Node, NodeKind};
use stb_core::math::Vec3;

use crate::geometry::multiply;

/// Surface key of drivable road meshes.
const ROAD_KEY: &str = "ROAD";
/// Side of a grid cell on the ground, metres. About a road's width, so each probe tests few triangles.
pub const CELL_M: f64 = 10.0;
/// Heights closer than this at one point are the same road layer, metres.
const SAME_LAYER_M: f64 = 1e-3;
/// Slack for points on a triangle's edge, in barycentric units.
const EDGE_SLACK: f64 = 1e-9;

/// A ground grid cell index: `(x, z)` divided by [`CELL_M`].
type Cell = (i64, i64);

/// Whether `name` is a road collision mesh: digits, then `ROAD`.
#[must_use]
pub fn is_road_mesh(name: &str) -> bool {
    // AC reads the leading digits as the physics id, then the surface key.
    let rest = name.trim_start_matches(|c: char| c.is_ascii_digit());
    rest.len() < name.len() && rest.starts_with(ROAD_KEY)
}

/// Whether `name` is any collision mesh: a physics number above 0, then a surface key
/// that starts with a letter (`1ROAD`, `01GRASS3`). A visual mesh has no number or 0.
#[must_use]
pub fn is_ground_mesh(name: &str) -> bool {
    // The leading digits are the physics id; all zeros means visual only.
    let rest = name.trim_start_matches(|c: char| c.is_ascii_digit());
    let id = &name[..name.len() - rest.len()];
    id.bytes().any(|b| b != b'0') && rest.starts_with(|c: char| c.is_ascii_alphabetic())
}

/// Picks the nodes whose meshes (and their children's meshes) a surface holds, by name.
type MeshFilter = fn(&str) -> bool;

/// Every road triangle of a track, ready for vertical probes.
#[derive(Debug, Default)]
pub struct RoadSurface {
    /// Triangles as three world points.
    triangles: Vec<[Vec3; 3]>,
    /// Triangle indices by the ground cells their bounding boxes touch.
    cells: HashMap<Cell, Vec<usize>>,
}

impl RoadSurface {
    /// The road surface of every model in `kn5s`.
    #[must_use]
    pub fn from_kn5s<'a>(kn5s: impl IntoIterator<Item = &'a Kn5>) -> Self {
        Self::with_filter(kn5s, is_road_mesh)
    }

    /// Every collision surface (any [`is_ground_mesh`] name) of every model in `kn5s`.
    #[must_use]
    pub fn ground_from_kn5s<'a>(kn5s: impl IntoIterator<Item = &'a Kn5>) -> Self {
        Self::with_filter(kn5s, is_ground_mesh)
    }

    /// The triangles of the meshes `wanted` picks in every model in `kn5s`.
    fn with_filter<'a>(kn5s: impl IntoIterator<Item = &'a Kn5>, wanted: MeshFilter) -> Self {
        // Collect the triangles, then bucket each one by its ground box.
        let mut surface = Self::default();
        for kn5 in kn5s {
            collect(&kn5.root, &IDENTITY, wanted, false, &mut surface.triangles);
        }
        for (index, tri) in surface.triangles.iter().enumerate() {
            let (lo, hi) = (cell_of(min_xz(tri)), cell_of(max_xz(tri)));
            for cx in lo.0..=hi.0 {
                for cz in lo.1..=hi.1 {
                    surface.cells.entry((cx, cz)).or_default().push(index);
                }
            }
        }
        surface
    }

    /// Whether there are no road triangles.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }

    /// Every triangle, as three world points.
    #[must_use]
    pub fn triangles(&self) -> &[[Vec3; 3]] {
        &self.triangles
    }

    /// Heights of every road surface directly above or below ground point `x`, `z`, metres.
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
}

/// Adds the world triangles of the meshes `wanted` picks under `node` (with parent
/// transform `parent`). `in_road` is set once an ancestor is picked, so meshes grouped
/// under a `1ROAD` dummy count too.
fn collect(
    node: &Node,
    parent: &[f32; 16],
    wanted: MeshFilter,
    in_road: bool,
    out: &mut Vec<[Vec3; 3]>,
) {
    // Dummies add their transform; picked meshes add their triangles.
    let road = in_road || wanted(&node.name);
    let world = match &node.kind {
        NodeKind::Dummy { matrix } => multiply(matrix, parent),
        NodeKind::Mesh(mesh) => {
            if road {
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
        collect(child, &world, wanted, road, out);
    }
}

/// Point `p` moved by row-major matrix `m` (row vector times matrix).
fn transform(p: [f32; 3], m: &[f32; 16]) -> Vec3 {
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
