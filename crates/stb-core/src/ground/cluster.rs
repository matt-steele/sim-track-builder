//! The ground solved one cluster of areas at a time (T-163). A cluster is a set of
//! areas whose outlines overlap or touch, joined in chains; areas in different
//! clusters share no ground.
//!
//! Solving clusters apart gives the same ground as one solve of every area (the same
//! triangles, and heights equal to the solver's tolerance):
//! - The triangulation inside a cluster's union is bounded by constraint edges, so
//!   no vertex of another cluster can take part in it (a constrained Delaunay
//!   triangulation only looks at points visible inside the region).
//! - The membrane system has no edge between two clusters, so it is one independent
//!   system per cluster, and conjugate gradients on each converge on its own, in
//!   the steps that cluster needs rather than the steps the hardest cluster needs.
//!
//! It is also what lets the editor re-solve only the cluster an edit touched.

use super::footprint::{FILL_SPACING_M, GroundError, GroundMesh, triangulate};
use super::membrane::solve_heights;
use super::outline::{AreaOutline, GroundVertex};
use super::snap::snap_rings;

/// The id prefix of the cutouts made for roads on the ground.
const CUTOUT_ID: &str = "cutout";
use super::pslg::MERGE_M;

/// A plan box: `(min x, min y, max x, max y)`, metres.
type PlanBox = (f64, f64, f64, f64);

/// The smallest box holding `outline`'s ring, grown by [`MERGE_M`] on every side so
/// outlines that only touch (within the distance the planar graph merges points)
/// count as overlapping.
fn plan_box(outline: &AreaOutline) -> PlanBox {
    let points = outline.seam.iter().chain(&outline.outer);
    let (x0, y0, x1, y1) = points.fold(
        (
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ),
        |(x0, y0, x1, y1), v: &GroundVertex| (x0.min(v.x), y0.min(v.y), x1.max(v.x), y1.max(v.y)),
    );
    (x0 - MERGE_M, y0 - MERGE_M, x1 + MERGE_M, y1 + MERGE_M)
}

/// Whether two plan boxes overlap or touch.
fn boxes_meet(a: PlanBox, b: PlanBox) -> bool {
    a.0 <= b.2 && b.0 <= a.2 && a.1 <= b.3 && b.1 <= a.3
}

/// The root of `i` in the union-find `parent`, shortening the path on the way.
fn root(parent: &mut [usize], mut i: usize) -> usize {
    // Find the root first, then point every visited node straight at it.
    let mut top = i;
    while parent[top] != top {
        top = parent[top];
    }
    while parent[i] != top {
        let next = parent[i];
        parent[i] = top;
        i = next;
    }
    top
}

/// The outlines grouped into clusters, as indexes into `outlines`. Two outlines are in
/// one cluster when their plan boxes meet, directly or through a chain of others; a
/// box test can only join areas that share no ground, never split ones that do.
/// Clusters come in the order of their first outline, each in the outlines' order.
#[must_use]
pub fn clusters(outlines: &[AreaOutline]) -> Vec<Vec<usize>> {
    let boxes: Vec<PlanBox> = outlines.iter().map(plan_box).collect();
    // Sweep along x: sorted by left side, a box only meets later boxes that start
    // before it ends, so most pairs are never compared.
    let mut order: Vec<usize> = (0..boxes.len()).collect();
    order.sort_by(|&a, &b| boxes[a].0.total_cmp(&boxes[b].0));
    let mut parent: Vec<usize> = (0..boxes.len()).collect();
    for (k, &i) in order.iter().enumerate() {
        for &j in &order[k + 1..] {
            if boxes[j].0 > boxes[i].2 {
                break;
            }
            if boxes_meet(boxes[i], boxes[j]) {
                let (ri, rj) = (root(&mut parent, i), root(&mut parent, j));
                parent[ri.max(rj)] = ri.min(rj);
            }
        }
    }
    // Gather each cluster under its root, in the outlines' order.
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut slot_of_root = vec![usize::MAX; boxes.len()];
    for i in 0..boxes.len() {
        let r = root(&mut parent, i);
        if slot_of_root[r] == usize::MAX {
            slot_of_root[r] = groups.len();
            groups.push(Vec::new());
        }
        groups[slot_of_root[r]].push(i);
    }
    groups
}

/// The outlines split into clusters (see [`clusters`]), each cluster's outlines
/// copied in order, ready to solve or to compare with last time's.
#[must_use]
pub fn cluster_outlines(outlines: &[AreaOutline]) -> Vec<Vec<AreaOutline>> {
    clusters(outlines)
        .into_iter()
        .map(|group| group.into_iter().map(|i| outlines[i].clone()).collect())
        .collect()
}

/// The finished ground under one cluster's `outlines`: triangulated with
/// [`FILL_SPACING_M`] and with interior heights from the membrane solve.
///
/// # Errors
/// [`GroundError`] if a coordinate cannot be triangulated (not finite or far too large).
pub fn cluster_ground(outlines: &[AreaOutline]) -> Result<GroundMesh, GroundError> {
    let mut mesh = triangulate(outlines, FILL_SPACING_M)?;
    solve_heights(&mut mesh);
    Ok(mesh)
}

/// [`cluster_ground`] for each of `groups`, in order. The clusters share nothing, so
/// they are solved side by side on up to [`std::thread::available_parallelism`]
/// threads, which end before this returns; one cluster is solved on this thread.
///
/// # Panics
/// Only if a solve itself panics; the panic is carried to the caller.
#[must_use]
pub fn solve_clusters(groups: &[&[AreaOutline]]) -> Vec<Result<GroundMesh, GroundError>> {
    let threads = std::thread::available_parallelism()
        .map_or(1, std::num::NonZero::get)
        .min(groups.len());
    if threads <= 1 {
        return groups.iter().map(|group| cluster_ground(group)).collect();
    }
    // Thread `t` takes clusters t, t + threads, ... so large and small ones mix.
    let mut results: Vec<Option<Result<GroundMesh, GroundError>>> = vec![None; groups.len()];
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|t| {
                scope.spawn(move || {
                    let mine = (t..groups.len()).step_by(threads);
                    mine.map(|i| (i, cluster_ground(groups[i])))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for worker in workers {
            // A worker only panics if a solve did; carry that panic to the caller.
            let done = match worker.join() {
                Ok(done) => done,
                Err(panic) => std::panic::resume_unwind(panic),
            };
            for (i, result) in done {
                results[i] = Some(result);
            }
        }
    });
    results
        .into_iter()
        .map(|r| r.expect("every cluster solved"))
        .collect()
}

/// The finished ground under every area in `outlines` (each already checked): each
/// cluster solved on its own (see the module notes), then joined into one mesh.
///
/// # Errors
/// [`GroundError`] as for [`cluster_ground`], from the first cluster that fails.
pub fn ground_mesh(outlines: &[AreaOutline]) -> Result<GroundMesh, GroundError> {
    ground_mesh_around(outlines, &[])
}

/// [`ground_mesh`] with the ground inside each of `roads` left out: closed rings of
/// roads lying on the ground (the pit lane), with the road's own vertices and heights.
/// An area that overlaps a road ends exactly on its edge instead of lying over it
/// (T-212, T-213). Roads no area reaches are ignored.
///
/// # Errors
/// [`GroundError`] as for [`ground_mesh`].
pub fn ground_mesh_around(
    outlines: &[AreaOutline],
    roads: &[Vec<GroundVertex>],
) -> Result<GroundMesh, GroundError> {
    // Step 1: the areas with a cutout for every road they reach.
    let all = with_cutouts(outlines, roads);
    // Step 2: solve each cluster, then join them.
    let groups = cluster_outlines(&all);
    let slices: Vec<&[AreaOutline]> = groups.iter().map(Vec::as_slice).collect();
    let parts = solve_clusters(&slices)
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
    Ok(GroundMesh::joined(&parts))
}

/// `outlines` followed by a cutout for each of `roads` that some area's box meets (a
/// road no area reaches matters to none).
fn with_cutouts(outlines: &[AreaOutline], roads: &[Vec<GroundVertex>]) -> Vec<AreaOutline> {
    let boxes: Vec<PlanBox> = outlines.iter().map(plan_box).collect();
    let mut all = outlines.to_vec();
    for (k, ring) in roads.iter().enumerate() {
        let cutout = AreaOutline::cutout(&format!("{CUTOUT_ID}{k}"), ring.clone());
        let reach = plan_box(&cutout);
        if boxes.iter().any(|&b| boxes_meet(b, reach)) {
            all.push(cutout);
        }
    }
    all
}

/// `outlines` as [`ground_mesh_around`] builds them: each area's outer boundary with its
/// vertices moved onto the road edges and the areas above it (see [`super::snap`]). The
/// land leaves out exactly these, so it meets the areas' mesh edge for edge (T-249).
#[must_use]
pub fn snapped_outlines(outlines: &[AreaOutline], roads: &[Vec<GroundVertex>]) -> Vec<AreaOutline> {
    // Step 1: snap each cluster's rings on their own, as the mesh does (areas in
    // different clusters share no ground, so they never snap to each other).
    let all = with_cutouts(outlines, roads);
    let mut snapped = outlines.to_vec();
    for group in clusters(&all) {
        let mut rings: Vec<Vec<GroundVertex>> = group.iter().map(|&i| all[i].ring()).collect();
        let movable: Vec<_> = group.iter().map(|&i| all[i].outer_interior()).collect();
        snap_rings(&mut rings, &movable);
        // Step 2: write the moved outer vertices back (a ring starts with them); a
        // cutout is not one of the areas and never moves.
        for ((&i, ring), range) in group.iter().zip(&rings).zip(&movable) {
            if let Some(outline) = snapped.get_mut(i) {
                for k in range.clone() {
                    outline.outer[k] = ring[k];
                }
            }
        }
    }
    snapped
}

impl GroundMesh {
    /// One mesh holding every mesh in `parts`, in order, each part's triangles
    /// renumbered to its vertices' new places.
    #[must_use]
    pub fn joined<'a>(parts: impl IntoIterator<Item = &'a GroundMesh>) -> GroundMesh {
        let mut whole = GroundMesh::default();
        for part in parts {
            // Each part's indexes move up by the vertices already in the whole.
            let base = whole.vertices.len();
            whole.vertices.extend_from_slice(&part.vertices);
            whole.fixed.extend_from_slice(&part.fixed);
            whole
                .triangles
                .extend(part.triangles.iter().map(|t| t.map(|i| i + base)));
            whole.surfaces.extend_from_slice(&part.surfaces);
        }
        whole
    }
}

#[cfg(test)]
mod tests;
