//! The land's grid of filler points: a staggered grid [`super::LAND_SPACING_M`] apart
//! (see the parent module's notes), kept clear of the holes and of the seam vertices,
//! each at the land's shaped height.

use spade::Point2;

use super::decks::Shaping;
use super::edge::Edge;
use super::{LandError, LandSpec, MAX_LAND_NODES, Node, ROW_SHIFT};
use crate::ground::fill::Buckets;
use crate::layout::PlanPoint;

/// The grid's first and last multiples of `spacing_m` covering `lo`..`hi` plus the margin
/// and the falling skirt beyond it.
pub(super) fn grid_range(lo: f64, hi: f64, spec: &LandSpec) -> (i64, i64) {
    (
        ((lo - spec.margin_m - spec.skirt_m) / spec.spacing_m).floor() as i64,
        ((hi + spec.margin_m + spec.skirt_m) / spec.spacing_m).ceil() as i64,
    )
}

/// The plan position of grid point `(i, j)`: column `i`, row `j`, with odd rows
/// shifted half a spacing east (the staggered grid, see the module notes).
pub(super) fn grid_point(i: i64, j: i64, spacing_m: f64) -> PlanPoint {
    let shift = if j.rem_euclid(2) == 1 { ROW_SHIFT } else { 0.0 };
    ((i as f64 + shift) * spacing_m, j as f64 * spacing_m)
}

/// The grid points outside every hole and at least half a spacing from every seam
/// vertex in `seam`, at the height `shaping` gives.
///
/// # Errors
/// [`LandError::TooLarge`] when the grid would have more than [`MAX_LAND_NODES`] points.
pub(super) fn grid_nodes(
    shaping: &Shaping,
    seam: &[Node],
    spec: &LandSpec,
) -> Result<Vec<Node>, LandError> {
    // The grid covers the seams' box plus the margin, on whole multiples of the spacing.
    let plans: Vec<PlanPoint> = seam.iter().map(|n| (n.position.x, n.position.y)).collect();
    let (lo, hi) = plans.iter().fold(
        (
            (f64::INFINITY, f64::INFINITY),
            (f64::NEG_INFINITY, f64::NEG_INFINITY),
        ),
        |(lo, hi), p| {
            (
                (lo.0.min(p.0), lo.1.min(p.1)),
                (hi.0.max(p.0), hi.1.max(p.1)),
            )
        },
    );
    let (i0, i1) = grid_range(lo.0, hi.0, spec);
    let (j0, j1) = grid_range(lo.1, hi.1, spec);
    let count = (i1 - i0 + 1).saturating_mul(j1 - j0 + 1);
    if usize::try_from(count).map_or(true, |n| n > MAX_LAND_NODES) {
        return Err(LandError::TooLarge);
    }
    // Every grid point clear of the holes and the seam vertices, at its shaped height.
    let near = Buckets::new(&plans, spec.spacing_m);
    let rows: Vec<i64> = (j0..=j1).collect();
    let edge = Edge::new(lo, hi, spec);
    Ok(shaped_rows(&rows, |j| {
        grid_row(shaping, &near, spec, (i0, i1), (j, &edge))
    }))
}

/// The nodes `row` gives for each of `rows`, in order. The heights are the costly part
/// of an export (T-029) and each row is shaped on its own, so the rows are split into
/// runs worked on side by side on up to [`std::thread::available_parallelism`] threads,
/// which end before this returns.
///
/// # Panics
/// Only if shaping a row panics; the panic is carried to the caller.
pub(super) fn shaped_rows(rows: &[i64], row: impl Fn(i64) -> Vec<Node> + Sync) -> Vec<Node> {
    // Step 1: one run per thread, at least one row each.
    let threads = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let run = rows.len().div_ceil(threads).max(1);
    let row = &row;
    // Step 2: each run on its own thread, joined in order so the nodes keep the grid's.
    std::thread::scope(|scope| {
        let workers: Vec<_> = rows
            .chunks(run)
            .map(|chunk| {
                scope.spawn(move || chunk.iter().flat_map(|&j| row(j)).collect::<Vec<_>>())
            })
            .collect();
        let mut nodes = Vec::new();
        for worker in workers {
            match worker.join() {
                Ok(done) => nodes.extend(done),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        nodes
    })
}

/// Grid row `row.0` from column `columns.0` to `columns.1`: the points outside every hole
/// and at least half a spacing from every seam vertex in `near`, at their shaped height
/// less the fall of the edge `row.1` (T-217).
pub(super) fn grid_row(
    shaping: &Shaping,
    near: &Buckets,
    spec: &LandSpec,
    columns: (i64, i64),
    row: (i64, &Edge),
) -> Vec<Node> {
    let (j, edge) = row;
    (columns.0..=columns.1)
        .map(|i| grid_point(i, j, spec.spacing_m))
        .filter(|&p| !shaping.holes.contains(p) && !near.any_near(p, spec.spacing_m / 2.0))
        .map(|p| Node {
            position: Point2::new(p.0, p.1),
            height_m: shaping.height(p) - edge.drop_at(p),
            seam: false,
        })
        .collect()
}
