//! Finding where a camera ray meets the ground, for clicking on the terrain.

use super::Heightfield;
use crate::handle::Ray;
use crate::math::Vec3;

/// Steps per grid spacing while marching along the ray: two, so no cell is skipped.
const STEPS_PER_CELL: f64 = 2.0;
/// Most marching steps for one ray, however long, so a far camera cannot stall the UI.
pub const MAX_RAY_STEPS: usize = 100_000;
/// Halvings used to refine a hit once it is bracketed (2^-24 of a step).
const REFINE_STEPS: usize = 24;

/// The first point within `max_distance_m` along `ray` where it passes below
/// the ground, inside the grid; `None` when it misses or starts underground.
#[must_use]
pub fn raycast(hf: &Heightfield, ray: &Ray, max_distance_m: f64) -> Option<Vec3> {
    // March in half-cell steps until the ray goes below the ground.
    if !(max_distance_m.is_finite() && max_distance_m > 0.0) {
        return None;
    }
    let step = (hf.spec().spacing_m / STEPS_PER_CELL).max(max_distance_m / MAX_RAY_STEPS as f64);
    let above = |t: f64| {
        let p = ray.at(t);
        p.y - hf.sample(p.x, p.z)
    };
    if above(0.0) < 0.0 {
        return None;
    }
    let mut t0 = 0.0;
    while t0 < max_distance_m {
        let t1 = (t0 + step).min(max_distance_m);
        if above(t1) <= 0.0 {
            // Bracketed: bisect, then accept the hit only over the grid.
            let hit = ray.at(refine(&above, t0, t1));
            return contains(hf, hit).then_some(hit);
        }
        t0 = t1;
    }
    None
}

/// Narrows `lo`..`hi` (above ground at `lo`, not at `hi`) to the crossing.
fn refine(above: &dyn Fn(f64) -> f64, mut lo: f64, mut hi: f64) -> f64 {
    for _ in 0..REFINE_STEPS {
        let mid = f64::midpoint(lo, hi);
        if above(mid) > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    hi
}

/// Whether a world point lies over the grid (X and Z within its extent).
fn contains(hf: &Heightfield, p: Vec3) -> bool {
    let g = hf.spec();
    let (c, r) = g.to_grid(p.x, p.z);
    (0.0..=(g.cols - 1) as f64).contains(&c) && (0.0..=(g.rows - 1) as f64).contains(&r)
}

#[cfg(test)]
mod tests;
