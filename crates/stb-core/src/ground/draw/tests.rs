//! Unit tests for the parent module.
use super::*;

#[test]
fn thinning_drops_clicks_too_close_to_the_last_kept() {
    let curve = [(0.0, 0.0), (0.2, 0.0), (5.0, 0.0), (5.1, 0.1), (10.0, 0.0)];
    assert_eq!(
        thin_curve(&curve),
        vec![(0.0, 0.0), (5.0, 0.0), (10.0, 0.0)]
    );
    assert!(thin_curve(&[]).is_empty());
}

#[test]
fn the_nearest_sample_is_found_with_its_distance() {
    let line = [(0.0, 0.0), (10.0, 0.0), (20.0, 0.0)];
    let (p, d) = nearest_sample(&line, (11.0, 3.0)).unwrap();
    assert_eq!(p, (10.0, 0.0));
    assert!((d - 1.0_f64.hypot(3.0)).abs() < 1e-9);
    assert!(nearest_sample(&[], (0.0, 0.0)).is_none());
}

#[test]
fn an_outer_edge_runs_from_the_first_knot_to_the_last() {
    let edge = outer_edge(&[(0.0, 0.0), (10.0, 5.0), (20.0, 0.0)]);
    assert_eq!(edge.first(), Some(&(0.0, 0.0)));
    assert_eq!(edge.last(), Some(&(20.0, 0.0)));
    assert!(edge.len() > 3);
}
