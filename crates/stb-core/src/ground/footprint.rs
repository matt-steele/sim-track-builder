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
use super::fill::{bounds, interior_points, is_flat_triangle, point_in_ring};
use super::outline::{AreaOutline, GroundVertex};
use super::pslg::planar_graph;
use super::snap::snap_rings;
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

/// Inserts every outline's polygon as constraint edges. The polygons are first made
/// a planar graph ([`planar_graph`]): where outlines cross, touch or overlap they share
/// a vertex, whose height is along the later outline's edge, so no two constraint
/// edges cross (T-143). An edge the triangulation still sees as crossing (rounding at
/// a near-miss) is left unconstrained rather than forced: that can only move which
/// surface a sliver of triangle takes, never fail the build.
fn insert_rings(cdt: &mut Cdt, rings: &[Vec<GroundVertex>]) -> Result<(), InsertionError> {
    let graph = planar_graph(rings);
    let handles: Vec<FixedVertexHandle> = graph
        .nodes
        .iter()
        .map(|v| cdt.insert(node(v.plan(), Some(v.height_m))))
        .collect::<Result<_, _>>()?;
    for [from, to] in graph.edges {
        let (from, to) = (handles[from], handles[to]);
        // Two graph vertices can land on one triangulation vertex; skip that edge.
        if from != to && cdt.can_add_constraint(from, to) {
            cdt.add_constraint(from, to);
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
    let mut rings: Vec<Vec<GroundVertex>> = outlines.iter().map(AreaOutline::ring).collect();
    // Outer-boundary vertices crowding a later outline's edge move onto it (T-194).
    let movable: Vec<_> = outlines.iter().map(AreaOutline::outer_interior).collect();
    snap_rings(&mut rings, &movable);
    let plans: Vec<Vec<PlanPoint>> = rings
        .iter()
        .map(|r| r.iter().map(GroundVertex::plan).collect())
        .collect();
    let mut cdt = Cdt::new();
    insert_rings(&mut cdt, &rings).map_err(GroundError)?;
    for (plan, outline) in plans.iter().zip(outlines) {
        // A cutout's inside is left out, so it needs no interior points.
        if outline.is_cutout() {
            continue;
        }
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

/// Every triangle inside at least one outline, with the surface of the topmost one
/// (none inside a cutout).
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
    // A ring's box rules most rings out before the costlier point-in-ring test (T-163).
    let boxes: Vec<(PlanPoint, PlanPoint)> = plans.iter().map(|plan| bounds(plan)).collect();
    let holds = |i: usize, p: PlanPoint| {
        let (lo, hi) = boxes[i];
        p.0 >= lo.0 && p.0 <= hi.0 && p.1 >= lo.1 && p.1 <= hi.1 && point_in_ring(p, &plans[i])
    };
    cdt.inner_faces()
        .filter_map(|face| {
            // The centroid decides which outlines hold the triangle.
            let corners = face.vertices().map(|v| v.fix().index());
            let [a, b, c] = face.positions();
            if is_flat_triangle((a.x, a.y), (b.x, b.y), (c.x, c.y)) {
                return None;
            }
            let centre = ((a.x + b.x + c.x) / 3.0, (a.y + b.y + c.y) / 3.0);
            let top = order.iter().rev().find(|&&i| holds(i, centre))?;
            // The top outline decides; a cutout (a road on the ground) is not ground here.
            (!outlines[*top].is_cutout()).then_some((corners, outlines[*top].surface))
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
mod andretti_tests;
#[cfg(test)]
mod cutout_tests;
#[cfg(test)]
mod tests;
