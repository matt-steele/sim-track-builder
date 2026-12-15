//! Unit tests for the parent module.
use super::*;
use crate::ground::test_support::rectangle;
use crate::ground::{GroundVertex, SurfaceKind};

/// A 10 × 10 m square ring sampled 1 m apart.
fn square() -> Vec<PlanPoint> {
    rectangle(
        "a",
        (0.0, 0.0, 10.0, 10.0),
        0,
        SurfaceKind::Gravel,
        &|_, _| 0.0,
    )
    .ring()
    .iter()
    .map(GroundVertex::plan)
    .collect()
}

#[test]
fn points_inside_and_outside_a_polygon() {
    // An L shape: the notch is outside.
    let l_shape = [
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 2.0),
        (2.0, 2.0),
        (2.0, 4.0),
        (0.0, 4.0),
    ];
    assert!(point_in_ring((1.0, 1.0), &l_shape));
    assert!(point_in_ring((1.0, 3.0), &l_shape));
    assert!(!point_in_ring((3.0, 3.0), &l_shape));
    assert!(!point_in_ring((5.0, 1.0), &l_shape));
    assert!(!point_in_ring((1.0, 1.0), &[]));
}

#[test]
fn bounds_hold_every_point() {
    assert_eq!(
        bounds(&[(1.0, 5.0), (-2.0, 3.0), (4.0, -1.0)]),
        ((-2.0, -1.0), (4.0, 5.0))
    );
}

#[test]
fn buckets_find_points_nearby_only() {
    let buckets = Buckets::new(&[(0.0, 0.0), (10.0, 10.0)], 2.0);
    assert!(buckets.any_near((0.5, 0.5), 1.0));
    assert!(buckets.any_near((-1.5, 0.0), 2.0));
    assert!(!buckets.any_near((5.0, 5.0), 2.0));
    assert_eq!(buckets.key((-0.5, 3.0)), (-1, 1));
}

#[test]
fn the_grid_fills_the_inside_clear_of_the_edges() {
    // At 2 m spacing, x and y in {2, 4, 6, 8}: the lines at 0 and 10 are on the edge.
    let ring = square();
    let points = interior_points(&ring, 2.0);
    assert_eq!(points.len(), 16);
    assert!(points.iter().all(|p| point_in_ring(*p, &ring)));
    assert!(
        points
            .iter()
            .all(|p| p.0 >= 2.0 && p.0 <= 8.0 && p.1 >= 2.0 && p.1 <= 8.0)
    );
    assert!(interior_points(&[], 2.0).is_empty());
}
