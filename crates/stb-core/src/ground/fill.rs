//! Interior points for an area's triangulation: a regular grid inside the outline,
//! kept clear of the boundary so no triangle is a sliver against it.

use std::collections::HashMap;

use crate::layout::PlanPoint;

/// A triangle flatter than this has no inside: its doubled area is below this share
/// of its longest side squared (about the sine of its sharpest angle). Points that
/// lie on one straight line in exact maths (a straight road edge) come out of float
/// maths a few 1e-15 off it, and the triangulation can join them into such slivers.
pub const FLAT_TRIANGLE_SHAPE: f64 = 1e-9;

/// Whether `p` lies inside the closed polygon `ring` (even-odd rule).
#[must_use]
pub fn point_in_ring(p: PlanPoint, ring: &[PlanPoint]) -> bool {
    // Count edges that a ray from p towards +x crosses.
    let mut inside = false;
    let mut j = ring.len().wrapping_sub(1);
    for (i, &a) in ring.iter().enumerate() {
        let b = ring[j];
        if (a.1 > p.1) != (b.1 > p.1) {
            let x = a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0);
            if p.0 < x {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

/// Whether the plan triangle `a b c` is flat: its corners lie on one line up to
/// [`FLAT_TRIANGLE_SHAPE`], so it covers no ground and has no inside to test.
#[must_use]
pub fn is_flat_triangle(a: PlanPoint, b: PlanPoint, c: PlanPoint) -> bool {
    // Twice the area against the longest side squared: scale free, 0 when collinear.
    let doubled_area = ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs();
    let side2 = |p: PlanPoint, q: PlanPoint| (p.0 - q.0).powi(2) + (p.1 - q.1).powi(2);
    let longest2 = side2(a, b).max(side2(b, c)).max(side2(c, a));
    doubled_area <= FLAT_TRIANGLE_SHAPE * longest2
}

/// The smallest box holding `ring`: `(min, max)` corners.
pub(super) fn bounds(ring: &[PlanPoint]) -> (PlanPoint, PlanPoint) {
    ring.iter().fold(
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
    )
}

/// Points bucketed into square cells `cell_m` wide, for nearby lookups (a ring's
/// vertices here; the land's seam vertices in `land`).
pub(super) struct Buckets {
    /// Cell side, metres.
    cell_m: f64,
    /// Points per cell.
    cells: HashMap<(i64, i64), Vec<PlanPoint>>,
}

impl Buckets {
    /// The cell holding `p`.
    fn key(&self, p: PlanPoint) -> (i64, i64) {
        (
            (p.0 / self.cell_m).floor() as i64,
            (p.1 / self.cell_m).floor() as i64,
        )
    }

    /// Buckets for `points`.
    pub(super) fn new(points: &[PlanPoint], cell_m: f64) -> Self {
        let mut buckets = Self {
            cell_m,
            cells: HashMap::new(),
        };
        for &p in points {
            let key = buckets.key(p);
            buckets.cells.entry(key).or_default().push(p);
        }
        buckets
    }

    /// Whether any point lies within `radius_m` (at most one cell) of `p`.
    pub(super) fn any_near(&self, p: PlanPoint, radius_m: f64) -> bool {
        // Look in the cell holding p and its eight neighbours.
        let (cx, cy) = self.key(p);
        (-1..=1).any(|dx| {
            (-1..=1).any(|dy| {
                self.cells.get(&(cx + dx, cy + dy)).is_some_and(|list| {
                    list.iter().any(|q| (q.0 - p.0).hypot(q.1 - p.1) < radius_m)
                })
            })
        })
    }
}

/// Grid points `spacing_m` apart inside `ring`, each at least half a spacing from
/// every ring vertex. The ring's vertices should be no further apart than the
/// spacing, so this also keeps the points clear of its edges.
#[must_use]
pub fn interior_points(ring: &[PlanPoint], spacing_m: f64) -> Vec<PlanPoint> {
    let ((x0, y0), (x1, y1)) = bounds(ring);
    let near = Buckets::new(ring, spacing_m);
    // Grid lines are on whole multiples of the spacing, so neighbouring areas share them.
    let (i0, i1) = (
        (x0 / spacing_m).ceil() as i64,
        (x1 / spacing_m).floor() as i64,
    );
    let (j0, j1) = (
        (y0 / spacing_m).ceil() as i64,
        (y1 / spacing_m).floor() as i64,
    );
    let mut points = Vec::new();
    for i in i0..=i1 {
        for j in j0..=j1 {
            let p = (i as f64 * spacing_m, j as f64 * spacing_m);
            if point_in_ring(p, ring) && !near.any_near(p, spacing_m / 2.0) {
                points.push(p);
            }
        }
    }
    points
}

#[cfg(test)]
mod tests;
