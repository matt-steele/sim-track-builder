//! Snaps an area's outer boundary onto the outlines stacked above it (T-194), so the
//! outside of the union of areas never has a near-coincident pair of edges.
//!
//! Two areas that leave the road at the same place (a gravel trap and the asphalt
//! run-off in front of it) have outer boundaries that run side by side for several
//! metres, a few centimetres apart, and swap which one is on the outside where they
//! cross. Each boundary's heights come from its own knots, so at the same place they
//! can differ by a decimetre. Between the two edges the triangulation then makes a
//! sliver, a few centimetres wide, climbing that decimetre: a step the validator's
//! `ground-gaps` check reports (and a wheel could catch).
//!
//! The fix is to let the top outline decide. A vertex of a lower outline's outer
//! boundary that lies within [`SNAP_M`] of a later outline's edge is moved onto that
//! edge and takes its height, so the two meet at a point instead of running side by
//! side. Anchors and the seam along the road never move: they hold the road's height.

use std::collections::HashMap;
use std::ops::Range;

use super::outline::GroundVertex;
use super::pslg::MERGE_M;

/// How close a vertex must be to a later outline's edge to be snapped onto it, metres.
/// A sliver this thin would need a wall-steep climb; well under the outline's own
/// sample spacing, so it never reshapes a boundary noticeably.
pub const SNAP_M: f64 = 0.25;
/// Steepest rise over run the land between a vertex and the edge it nearly touches may
/// have (T-249): the ground gap check reads 2 cm past an open edge and tolerates 5 cm,
/// so 2.5; a little under it, so a strip right at the limit still passes.
pub const MAX_STRIP_SLOPE: f64 = 2.0;
/// The furthest a vertex is snapped, however big the step to the edge (T-249), metres.
pub const SNAP_MAX_M: f64 = 1.0;
/// Side of the grid cells the edges are sorted into, metres.
const CELL_M: f64 = 4.0;

/// An edge of a ring: which ring and which of its edges (from vertex `edge` to the next).
type EdgeRef = (usize, usize);

/// A grid cell.
type Cell = (i64, i64);

/// The cell holding plan point `(x, y)`.
#[allow(clippy::cast_possible_truncation)]
fn cell_of(x: f64, y: f64) -> Cell {
    ((x / CELL_M).floor() as i64, (y / CELL_M).floor() as i64)
}

/// How far a vertex `step_m` above or below an edge is snapped onto it, metres: the
/// strip left between them would fall steeper than [`MAX_STRIP_SLOPE`] within that, so
/// it is [`SNAP_M`] at least and [`SNAP_MAX_M`] at most (T-249).
fn reach_for(step_m: f64) -> f64 {
    (step_m.abs() / MAX_STRIP_SLOPE).clamp(SNAP_M, SNAP_MAX_M)
}

/// The edges of `rings` by grid cell, each edge in every cell its box (grown by twice
/// [`SNAP_MAX_M`], for neighbours that move before it is searched) touches.
fn edge_grid(rings: &[Vec<GroundVertex>]) -> HashMap<Cell, Vec<EdgeRef>> {
    let mut grid: HashMap<Cell, Vec<EdgeRef>> = HashMap::new();
    let grow = 2.0 * SNAP_MAX_M;
    for (r, ring) in rings.iter().enumerate() {
        for (e, a) in ring.iter().enumerate() {
            // The box of the edge from this vertex to the next, grown.
            let b = ring[(e + 1) % ring.len()];
            let lo = cell_of(a.x.min(b.x) - grow, a.y.min(b.y) - grow);
            let hi = cell_of(a.x.max(b.x) + grow, a.y.max(b.y) + grow);
            for cx in lo.0..=hi.0 {
                for cy in lo.1..=hi.1 {
                    grid.entry((cx, cy)).or_default().push((r, e));
                }
            }
        }
    }
    grid
}

/// The point on edge `a` to `b` nearest `p`, with its height mixed along the edge,
/// and how far it is from `p`.
fn nearest_on_edge(p: GroundVertex, a: GroundVertex, b: GroundVertex) -> (GroundVertex, f64) {
    // The fraction along the edge of the foot of the perpendicular, kept on the edge.
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length2 = dx * dx + dy * dy;
    let t = if length2 > 0.0 {
        (((p.x - a.x) * dx + (p.y - a.y) * dy) / length2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let at = GroundVertex {
        x: a.x + dx * t,
        y: a.y + dy * t,
        height_m: a.height_m + (b.height_m - a.height_m) * t,
    };
    (at, (at.x - p.x).hypot(at.y - p.y))
}

/// Where `p` of ring `k` should go: the nearest point of any edge of a later ring
/// within its [`reach_for`] the step in height, unless `p` is already on one (then it
/// stays).
fn snapped(
    p: GroundVertex,
    k: usize,
    rings: &[Vec<GroundVertex>],
    grid: &HashMap<Cell, Vec<EdgeRef>>,
) -> Option<GroundVertex> {
    let mut best: Option<(GroundVertex, f64)> = None;
    for &(r, e) in grid.get(&cell_of(p.x, p.y)).into_iter().flatten() {
        // Only later outlines decide; earlier ones snap to this one instead.
        if r <= k {
            continue;
        }
        let ring = &rings[r];
        let (at, distance) = nearest_on_edge(p, ring[e], ring[(e + 1) % ring.len()]);
        // A step in height widens how far the edge pulls `p` (a sliver must not climb it).
        if distance > reach_for(p.height_m - at.height_m) {
            continue;
        }
        if best.is_none_or(|(_, d)| distance < d) {
            best = Some((at, distance));
        }
    }
    // Already on an edge (a shared vertex or a crossing found later) needs no move.
    best.filter(|&(_, d)| d > MERGE_M).map(|(at, _)| at)
}

/// Moves each ring's `movable` vertices onto the later rings' edges they lie within
/// reach of (see [`reach_for`]), taking those edges' heights. Rings go last to first,
/// so the edges a ring snaps to are already final.
pub fn snap_rings(rings: &mut [Vec<GroundVertex>], movable: &[Range<usize>]) {
    // The grid holds every edge once; positions are read live from `rings`, which only
    // ever move by less than `SNAP_MAX_M`, the margin the boxes were grown by.
    let grid = edge_grid(rings);
    for k in (0..rings.len().saturating_sub(1)).rev() {
        // Work out this ring's moves against the (shared) later rings, then apply them.
        let moves: Vec<(usize, GroundVertex)> = movable[k]
            .clone()
            .filter_map(|i| snapped(rings[k][i], k, rings, &grid).map(|at| (i, at)))
            .collect();
        for (i, at) in moves {
            rings[k][i] = at;
        }
    }
}

#[cfg(test)]
mod tests;
