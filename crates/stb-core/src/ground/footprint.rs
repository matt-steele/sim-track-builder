//! The ground under every area as one triangle mesh: each outline's polygon is a
//! constraint in a constrained Delaunay triangulation (the `spade` crate), with a
//! regular grid of interior points. Overlapping areas are layers: a triangle takes
//! the surface of the highest layer whose polygon holds it, and heights are only
//! fixed on the outside of the union, so overlaps never make a step (design, "Layers").

use std::collections::HashMap;
use std::fmt;

use spade::handles::FixedVertexHandle;
use spade::{ConstrainedDelaunayTriangulation, HasPosition, InsertionError, Point2, Triangulation};

use super::area::SurfaceKind;
use super::fill::{interior_points, is_flat_triangle, point_in_ring};
use super::outline::{AreaOutline, GroundVertex};
use crate::layout::PlanPoint;

/// Spacing of the interior grid points, metres. Fine enough to follow a raised
/// point's slope, coarse enough that a large trap stays a few thousand vertices.
pub const FILL_SPACING_M: f64 = 2.0;

/// A vertex in the triangulation: its plan position and, on an outline, its height.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Node {
    /// Plan position, metres.
    position: Point2<f64>,
    /// Height from the outline, or `None` for an interior point the solver sets.
    height: Option<f64>,
}

impl HasPosition for Node {
    type Scalar = f64;

    /// The plan position.
    fn position(&self) -> Point2<f64> {
        self.position
    }
}

/// The triangulation the ground is built in.
type Cdt = ConstrainedDelaunayTriangulation<Node>;

/// The ground under every area as one mesh, in the plan view.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GroundMesh {
    /// The vertices: plan position and height (interior heights are 0 until solved).
    pub vertices: Vec<GroundVertex>,
    /// Whether each vertex's height is fixed by the outside of the union of areas.
    pub fixed: Vec<bool>,
    /// Triangles as vertex indices, counter-clockwise in the plan view.
    pub triangles: Vec<[usize; 3]>,
    /// Each triangle's surface.
    pub surfaces: Vec<SurfaceKind>,
}

/// Why the ground could not be triangulated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroundError(pub InsertionError);

impl fmt::Display for GroundError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "an area's outline could not be triangulated ({:?})",
            self.0
        )
    }
}

impl std::error::Error for GroundError {}

/// A node at `p` with `height`.
fn node(p: PlanPoint, height: Option<f64>) -> Node {
    Node {
        position: Point2::new(p.0, p.1),
        height,
    }
}

/// The height at `p` on the segment from `a` to `b`, mixed by how far along it lies.
fn height_along(a: Node, b: Node, p: Point2<f64>) -> Option<f64> {
    let (ha, hb) = (a.height?, b.height?);
    let (dx, dy) = (b.position.x - a.position.x, b.position.y - a.position.y);
    let length2 = dx * dx + dy * dy;
    let t = ((p.x - a.position.x) * dx + (p.y - a.position.y) * dy) / length2;
    Some(ha + (hb - ha) * t.clamp(0.0, 1.0))
}

/// Inserts each outline's polygon as constraint edges. Where two outlines cross,
/// the new vertex takes the height along the edge being added.
fn insert_rings(cdt: &mut Cdt, rings: &[Vec<GroundVertex>]) -> Result<(), InsertionError> {
    for ring in rings {
        let handles: Vec<FixedVertexHandle> = ring
            .iter()
            .map(|v| cdt.insert(node(v.plan(), Some(v.height_m))))
            .collect::<Result<_, _>>()?;
        for (i, &from) in handles.iter().enumerate() {
            let to = handles[(i + 1) % handles.len()];
            if from == to {
                continue;
            }
            let (a, b) = (*cdt.vertex(from).data(), *cdt.vertex(to).data());
            cdt.add_constraint_and_split(from, to, |p| Node {
                position: p,
                height: height_along(a, b, p),
            });
        }
    }
    Ok(())
}

/// Builds the ground mesh for `outlines` (each already checked), with interior
/// points `spacing_m` apart.
///
/// # Errors
/// [`GroundError`] if a coordinate cannot be triangulated (not finite or far too large).
pub fn triangulate(outlines: &[AreaOutline], spacing_m: f64) -> Result<GroundMesh, GroundError> {
    let rings: Vec<Vec<GroundVertex>> = outlines.iter().map(AreaOutline::ring).collect();
    let plans: Vec<Vec<PlanPoint>> = rings
        .iter()
        .map(|r| r.iter().map(GroundVertex::plan).collect())
        .collect();
    let mut cdt = Cdt::new();
    insert_rings(&mut cdt, &rings).map_err(GroundError)?;
    for plan in &plans {
        for p in interior_points(plan, spacing_m) {
            cdt.insert(node(p, None)).map_err(GroundError)?;
        }
    }
    // The top layer wins: later in this order means on top.
    let mut order: Vec<usize> = (0..outlines.len()).collect();
    order.sort_by_key(|&i| outlines[i].layer);
    let faces = classify(&cdt, &plans, &order, outlines);
    Ok(compact(&cdt, &faces))
}

/// The finished ground under `outlines`: triangulated with [`FILL_SPACING_M`] and
/// with interior heights from the membrane solve.
///
/// # Errors
/// [`GroundError`] as for [`triangulate`].
pub fn ground_mesh(outlines: &[AreaOutline]) -> Result<GroundMesh, GroundError> {
    let mut mesh = triangulate(outlines, FILL_SPACING_M)?;
    super::membrane::solve_heights(&mut mesh);
    Ok(mesh)
}

/// Every triangle inside at least one outline, with the surface of the topmost one.
/// Flat triangles are left out: where a straight outline edge lies on the outside of
/// the triangulation, its vertices can be joined into slivers with no inside, whose
/// centre lands on the edge itself and so falls either side of it by rounding. Kept,
/// such a sliver hid the edge from the outside, so its heights were not fixed and the
/// solve moved them off the road (T-088).
fn classify(
    cdt: &Cdt,
    plans: &[Vec<PlanPoint>],
    order: &[usize],
    outlines: &[AreaOutline],
) -> Vec<([usize; 3], SurfaceKind)> {
    cdt.inner_faces()
        .filter_map(|face| {
            // The centroid decides which outlines hold the triangle.
            let corners = face.vertices().map(|v| v.fix().index());
            let [a, b, c] = face.positions();
            if is_flat_triangle((a.x, a.y), (b.x, b.y), (c.x, c.y)) {
                return None;
            }
            let centre = ((a.x + b.x + c.x) / 3.0, (a.y + b.y + c.y) / 3.0);
            let top = order
                .iter()
                .rev()
                .find(|&&i| point_in_ring(centre, &plans[i]))?;
            Some((corners, outlines[*top].surface))
        })
        .collect()
}

/// The mesh made of `faces`: only the vertices they use, renumbered, with the
/// vertices on the outside of the union marked fixed.
fn compact(cdt: &Cdt, faces: &[([usize; 3], SurfaceKind)]) -> GroundMesh {
    // An edge used by one kept triangle lies on the outside of the union.
    let mut edge_uses: HashMap<(usize, usize), u32> = HashMap::new();
    for (tri, _) in faces {
        for k in 0..3 {
            let (a, b) = (tri[k], tri[(k + 1) % 3]);
            *edge_uses.entry((a.min(b), a.max(b))).or_default() += 1;
        }
    }
    let mut mesh = GroundMesh::default();
    let mut renumber: HashMap<usize, usize> = HashMap::new();
    let mut add = |old: usize, mesh: &mut GroundMesh| {
        *renumber.entry(old).or_insert_with(|| {
            let n = *cdt.vertex(FixedVertexHandle::from_index(old)).data();
            mesh.vertices.push(GroundVertex {
                x: n.position.x,
                y: n.position.y,
                height_m: n.height.unwrap_or(0.0),
            });
            mesh.fixed.push(false);
            mesh.vertices.len() - 1
        })
    };
    for (tri, surface) in faces {
        let new = tri.map(|old| add(old, &mut mesh));
        mesh.triangles.push(new);
        mesh.surfaces.push(*surface);
    }
    // Fix the outside's vertices that carry an outline height.
    for (&(a, b), &uses) in &edge_uses {
        if uses == 1 {
            for old in [a, b] {
                let has_height = cdt
                    .vertex(FixedVertexHandle::from_index(old))
                    .data()
                    .height
                    .is_some();
                mesh.fixed[renumber[&old]] |= has_height;
            }
        }
    }
    mesh
}

#[cfg(test)]
mod tests;
