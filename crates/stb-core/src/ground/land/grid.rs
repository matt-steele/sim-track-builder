//! The land's grid of filler points: a staggered grid [`super::LAND_SPACING_M`] apart
//! (see the parent module's notes), kept clear of the holes and of the seam vertices,
//! each at the land's shaped height.

use spade::Point2;

use super::decks::Shaping;
use super::{LandError, LandSpec, MAX_LAND_NODES, Node, ROW_SHIFT};
use crate::ground::fill::Buckets;
use crate::layout::PlanPoint;

/// The grid's first and last multiples of `spacing_m` covering `lo`..`hi` plus `margin_m`.
pub(super) fn grid_range(lo: f64, hi: f64, spec: &LandSpec) -> (i64, i64) {
    (
        ((lo - spec.margin_m) / spec.spacing_m).floor() as i64,
        ((hi + spec.margin_m) / spec.spacing_m).ceil() as i64,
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
    let mut nodes = Vec::new();
    for j in j0..=j1 {
        for i in i0..=i1 {
            let p = grid_point(i, j, spec.spacing_m);
            if shaping.holes.contains(p) || near.any_near(p, spec.spacing_m / 2.0) {
                continue;
            }
            nodes.push(Node {
                position: Point2::new(p.0, p.1),
                height_m: shaping.height(p),
                seam: false,
            });
        }
    }
    Ok(nodes)
}
