//! Unit tests for the parent module.
use super::*;

/// Distance between two points, for the assertions.
fn gap(a: PlanPoint, b: PlanPoint) -> f64 {
    distance(a, b)
}

#[test]
fn fewer_than_two_knots_come_back_unchanged() {
    // Nothing to join: the knots are the curve.
    assert_eq!(catmull_rom(&[], 1.0), (vec![], vec![]));
    assert_eq!(catmull_rom(&[(1.0, 2.0)], 1.0), (vec![(1.0, 2.0)], vec![0]));
}

#[test]
fn the_curve_passes_through_every_knot_at_the_reported_index() {
    // Each knot appears exactly in the samples, in order.
    let knots = [(0.0, 0.0), (10.0, 5.0), (20.0, -3.0), (25.0, 10.0)];
    let (points, at_knot) = catmull_rom(&knots, 1.0);
    assert_eq!(at_knot.len(), knots.len());
    for (k, &i) in knots.iter().zip(&at_knot) {
        assert!(gap(*k, points[i]) < 1e-9, "{k:?} vs {:?}", points[i]);
    }
    assert_eq!(*at_knot.last().unwrap(), points.len() - 1);
}

#[test]
fn samples_are_about_one_step_apart() {
    // No two neighbouring samples are much further apart than the step.
    let knots = [(0.0, 0.0), (30.0, 20.0), (60.0, 0.0)];
    let (points, _) = catmull_rom(&knots, 1.0);
    let widest = points
        .windows(2)
        .map(|w| gap(w[0], w[1]))
        .fold(0.0, f64::max);
    assert!(widest < 1.5, "widest gap {widest}");
}

#[test]
fn collinear_knots_give_a_straight_line() {
    // Points on a line stay on it.
    let (points, _) = catmull_rom(&[(0.0, 0.0), (5.0, 0.0), (12.0, 0.0)], 1.0);
    assert!(points.iter().all(|p| p.1.abs() < 1e-9));
    assert!(points.windows(2).all(|w| w[1].0 > w[0].0));
}

#[test]
fn repeated_knots_do_not_divide_by_zero() {
    // A duplicate knot gives finite samples (the area check refuses it later).
    let (points, _) = catmull_rom(&[(0.0, 0.0), (0.0, 0.0), (4.0, 0.0)], 1.0);
    assert!(points.iter().all(|p| p.0.is_finite() && p.1.is_finite()));
}

#[test]
fn helpers_mix_and_mirror() {
    // A blend halfway, and a phantom knot mirrored through the end.
    assert_eq!(mix((0.0, 0.0), (2.0, 4.0), 0.0, 2.0, 1.0), (1.0, 2.0));
    assert_eq!(phantom((1.0, 1.0), (3.0, 2.0)), (-1.0, 0.0));
    let quad = [(-1.0, 0.0), (0.0, 0.0), (1.0, 0.0), (2.0, 0.0)];
    assert!(gap(segment_point(quad, 0.5), (0.5, 0.0)) < 1e-9);
}
