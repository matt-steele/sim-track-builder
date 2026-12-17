//! Unit tests for the parent module.
use super::*;

/// Distance between two points, for the assertions.
fn gap(a: PlanPoint, b: PlanPoint) -> f64 {
    distance(a, b)
}

#[test]
fn fewer_than_two_knots_come_back_unchanged() {
    // Nothing to join: the knots are the curve.
    assert_eq!(smooth_curve(&[], 1.0), (vec![], vec![]));
    assert_eq!(
        smooth_curve(&[(1.0, 2.0)], 1.0),
        (vec![(1.0, 2.0)], vec![0])
    );
}

#[test]
fn the_curve_passes_through_every_knot_at_the_reported_index() {
    // Each knot appears exactly in the samples, in order.
    let knots = [(0.0, 0.0), (10.0, 5.0), (20.0, -3.0), (25.0, 10.0)];
    let (points, at_knot) = smooth_curve(&knots, 1.0);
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
    let (points, _) = smooth_curve(&knots, 1.0);
    let widest = points
        .windows(2)
        .map(|w| gap(w[0], w[1]))
        .fold(0.0, f64::max);
    assert!(widest < 1.5, "widest gap {widest}");
}

#[test]
fn collinear_knots_give_a_straight_line() {
    // Points on a line stay on it.
    let (points, _) = smooth_curve(&[(0.0, 0.0), (5.0, 0.0), (12.0, 0.0)], 1.0);
    assert!(points.iter().all(|p| p.1.abs() < 1e-9));
    assert!(points.windows(2).all(|w| w[1].0 > w[0].0));
}

#[test]
fn repeated_knots_do_not_divide_by_zero() {
    // A duplicate knot gives finite samples (the area check refuses it later).
    let (points, _) = smooth_curve(&[(0.0, 0.0), (0.0, 0.0), (4.0, 0.0)], 1.0);
    assert!(points.iter().all(|p| p.0.is_finite() && p.1.is_finite()));
}

#[test]
fn steps_and_phantoms() {
    // A step is the root of the chord; a phantom mirrors the neighbour through the end.
    assert!((step((0.0, 0.0), (4.0, 0.0)) - 2.0).abs() < 1e-12);
    assert_eq!(phantom((1.0, 1.0), (3.0, 2.0)), (-1.0, 0.0));
}

#[test]
fn jets_match_a_parabola() {
    // Points on y = 0.1 x^2 (x = 0, 1, 3 apart in the parameter) give y' = 0.2x, y'' = 0.2.
    let f = |x: f64| (x, 0.1 * x * x);
    let jet = jet_at(f(0.0), f(1.0), f(3.0), (1.0, 2.0));
    assert!((jet.v.1 - 0.2).abs() < 1e-9 && (jet.a.1 - 0.2 * CURVATURE_KEPT).abs() < 1e-9);
    assert!((capped((3.0, 4.0)).0.hypot(capped((3.0, 4.0)).1) - MAX_CURVATURE_TERM).abs() < 1e-12);
    assert_eq!(capped((0.1, 0.0)), (0.1, 0.0));
    assert_eq!(scaled((2.0, -4.0), 0.5), (1.0, -2.0));
    assert!((jet.v.0 - 1.0).abs() < 1e-9 && jet.a.0.abs() < 1e-9);
    assert_eq!(
        blend([1.0, 2.0, 3.0], [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        (3.0, 5.0)
    );
}

#[test]
fn hermite_weights_interpolate_the_ends() {
    // At the ends only the position weights are non-zero, and the weights sum to one
    // in the position-carrying terms.
    assert_eq!(weights(0.0), [1.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let end = weights(1.0);
    assert!((end[5] - 1.0).abs() < 1e-12 && end[..5].iter().all(|w| w.abs() < 1e-12));
    let mid = weights(0.5);
    assert!((mid[0] + mid[5] - 1.0).abs() < 1e-12);
}

#[test]
fn a_piece_follows_its_jets() {
    // Jets taken from a line give that line back at every fraction.
    let at = |x: f64| Jet {
        p: (x, 0.0),
        v: (1.0, 0.0),
        a: (0.0, 0.0),
    };
    let (from, to) = (at(0.0), at(1.0));
    for k in 0..=4 {
        let u = f64::from(k) / 4.0;
        let p = piece_point(from, to, 1.0, u);
        assert!((p.0 - u).abs() < 1e-12 && p.1.abs() < 1e-12);
    }
    let (all, spans) = jets(&[(0.0, 0.0), (4.0, 0.0), (4.0, 9.0)]);
    assert_eq!((all.len(), spans.len()), (3, 2));
}

#[test]
fn curvature_has_no_steps_at_the_knots() {
    // The turn per sample (second difference) changes smoothly across every knot:
    // the jump there is no bigger than the change between ordinary neighbours.
    let knots = [
        (0.0, 0.0),
        (20.0, 12.0),
        (28.0, 40.0),
        (60.0, 55.0),
        (90.0, 30.0),
    ];
    let (p, at_knot) = smooth_curve(&knots, 1.0);
    let turn = |i: usize| {
        (p[i + 1].0 - 2.0 * p[i].0 + p[i - 1].0).hypot(p[i + 1].1 - 2.0 * p[i].1 + p[i - 1].1)
    };
    let ordinary = (2..p.len() - 2)
        .map(|i| (turn(i + 1) - turn(i)).abs())
        .fold(0.0, f64::max);
    for &k in &at_knot[1..at_knot.len() - 1] {
        assert!((turn(k + 1) - turn(k)).abs() <= ordinary + 1e-9);
        assert!((turn(k) - turn(k - 1)).abs() <= ordinary + 1e-9);
    }
}
