//! Unit tests for the land's staggered grid (T-029).

use spade::Point2;

use super::LandSpec;
use super::edge::Edge;
use super::tests::{small, square_hole};
use super::{Node, grid_point, grid_row, shaped_rows, shaping};
use crate::ground::fill::Buckets;
use crate::ground::{GroundVertex, Landform};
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

/// A flat node at `(x, j)` that records which row made it.
fn row_node(x: f64, j: i64) -> Node {
    Node {
        position: Point2::new(x, j as f64),
        height_m: 0.0,
        seam: false,
    }
}

#[test]
fn shaped_rows_keep_the_grid_order_whatever_the_threads() {
    // More rows than any machine has threads, some of them empty, all in order.
    let rows: Vec<i64> = (-40..60).collect();
    let row = |j: i64| {
        (0..j.rem_euclid(3))
            .map(|i| row_node(i as f64, j))
            .collect()
    };
    let made = shaped_rows(&rows, row);
    let one_by_one: Vec<Node> = rows.iter().flat_map(|&j| row(j)).collect();
    assert_eq!(made, one_by_one);
    assert!(shaped_rows(&[], row).is_empty());
}

#[test]
fn a_grid_row_skips_the_hole_and_the_seam_and_shapes_the_rest() {
    // Row 5 (20 m north) crosses the square hole from 0 to 40 m and its seam.
    let (sources, spec) = (square_hole(1.0), small());
    let land = Landform::new(&[]);
    let shaping = shaping(&sources, &land, &spec, None);
    let seam: Vec<PlanPoint> = sources.seams[0].iter().map(GroundVertex::plan).collect();
    let near = Buckets::new(&seam, spec.spacing_m);
    let edge = Edge::new((0.0, 0.0), (40.0, 40.0), &spec);
    let nodes = grid_row(&shaping, &near, &spec, (-5, 15), (5, &edge));
    let xs: Vec<f64> = nodes.iter().map(|n| n.position.x).collect();
    assert!(xs.iter().any(|&x| x < 0.0) && xs.iter().any(|&x| x > 40.0));
    assert!(xs.iter().all(|&x| !(0.0..=40.0).contains(&x)), "{xs:?}");
    for node in nodes {
        let p = (node.position.x, node.position.y);
        assert_eq!(node.height_m, shaping.height(p));
        assert!(!node.seam);
    }
}

#[test]
fn a_grid_row_past_the_box_sinks_by_the_edge_drop() {
    // A 10 m box with no margin and a 20 m skirt dropping 6 m: row 10 (40 m north) is
    // 30 m past the box, well into the level end of the fall, so it sits 6 m low.
    let spec = LandSpec {
        margin_m: 1.0,
        skirt_m: 20.0,
        skirt_drop_m: 6.0,
        ..small()
    };
    let (sources, land) = (square_hole(1.0), Landform::new(&[]));
    let shaping = shaping(&sources, &land, &spec, None);
    let near = Buckets::new(&[], spec.spacing_m);
    let edge = Edge::new((0.0, 0.0), (10.0, 10.0), &spec);
    let nodes = grid_row(&shaping, &near, &spec, (0, 3), (10, &edge));
    assert!(!nodes.is_empty());
    for node in nodes {
        let p = (node.position.x, node.position.y);
        assert!((node.height_m - (shaping.height(p) - 6.0)).abs() < 1e-9);
    }
}
