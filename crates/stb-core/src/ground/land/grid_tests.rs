//! Unit tests for the land's staggered grid (T-029).

use super::grid_point;
use crate::layout::PlanPoint;

#[test]
fn odd_grid_rows_are_shifted_half_a_spacing() {
    assert_eq!(grid_point(0, 0, 4.0), (0.0, 0.0));
    assert_eq!(grid_point(2, 1, 4.0), (10.0, 4.0));
    assert_eq!(grid_point(-1, -1, 4.0), (-2.0, -4.0));
    assert_eq!(grid_point(3, -2, 4.0), (12.0, -8.0));
}

#[test]
fn the_staggered_grid_has_one_delaunay_triangulation() {
    // A square grid's cells are four points on an empty circle, a tie the triangulation
    // must break with exact arithmetic. On the staggered grid every circle through
    // four points holds another point inside, so no such tie ever reaches it.
    let patch: Vec<PlanPoint> = (0..4)
        .flat_map(|j| (0..4).map(move |i| grid_point(i, j, 4.0)))
        .collect();
    let n = patch.len();
    for a in 0..n {
        for b in a + 1..n {
            for c in b + 1..n {
                let Some((centre, r2)) = circle(patch[a], patch[b], patch[c]) else {
                    continue;
                };
                let d2 = |p: PlanPoint| (p.0 - centre.0).powi(2) + (p.1 - centre.1).powi(2);
                let on = patch.iter().filter(|&&p| (d2(p) - r2).abs() < 1e-9).count();
                let inside = patch.iter().any(|&p| d2(p) < r2 - 1e-9);
                assert!(
                    on == 3 || inside,
                    "points {a} {b} {c} share an empty circle"
                );
            }
        }
    }
}

/// The centre and squared radius of the circle through `a`, `b` and `c`, or `None`
/// when they lie on a line.
fn circle(p: PlanPoint, q: PlanPoint, r: PlanPoint) -> Option<(PlanPoint, f64)> {
    // The standard circumcentre formula; a zero denominator means a straight line.
    let den = 2.0 * (p.0 * (q.1 - r.1) + q.0 * (r.1 - p.1) + r.0 * (p.1 - q.1));
    if den.abs() < 1e-9 {
        return None;
    }
    let sq = |v: PlanPoint| v.0 * v.0 + v.1 * v.1;
    let cx = (sq(p) * (q.1 - r.1) + sq(q) * (r.1 - p.1) + sq(r) * (p.1 - q.1)) / den;
    let cy = (sq(p) * (r.0 - q.0) + sq(q) * (p.0 - r.0) + sq(r) * (q.0 - p.0)) / den;
    Some(((cx, cy), (p.0 - cx).powi(2) + (p.1 - cy).powi(2)))
}
