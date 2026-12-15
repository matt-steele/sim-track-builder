//! Unit tests for the bounded minimum-curvature solve.

use super::*;

/// A straight centreline along +x with rows every metre and the bounds and start offsets given.
fn straight(bound: &[f64], start: &[f64]) -> CurvatureProblem {
    let n = bound.len();
    CurvatureProblem {
        cx: (0..n).map(|i| i as f64).collect(),
        cy: vec![0.0; n],
        nx: vec![0.0; n],
        ny: vec![1.0; n],
        bound: bound.to_vec(),
        start: start.to_vec(),
        ..CurvatureProblem::default()
    }
}

/// Start offsets: `ends` on the two rows at each end, `middle` elsewhere.
fn start(n: usize, ends: f64, middle: f64) -> Vec<f64> {
    (0..n)
        .map(|i| if i < 2 || i >= n - 2 { ends } else { middle })
        .collect()
}

#[test]
fn keeps_a_straight_line_straight() {
    let out = minimum_curvature(&straight(&[3.0; 20], &start(20, 2.0, -3.0)));
    assert!(out.iter().all(|o| (o - 2.0).abs() < 1e-4));
}

#[test]
fn never_leaves_its_bounds_and_holds_both_ends() {
    let bound: Vec<f64> = (0..40)
        .map(|i| if i > 15 && i < 25 { 0.5 } else { 3.0 })
        .collect();
    let out = minimum_curvature(&straight(&bound, &start(40, 2.0, 0.0)));
    for (o, b) in out.iter().zip(&bound) {
        assert!(o.abs() <= b + 1e-12);
    }
    assert_eq!([out[0], out[1], out[38], out[39]], [2.0, 2.0, 2.0, 2.0]);
    // The narrow middle holds the line down to its edge.
    let top = out[16..25].iter().copied().fold(f64::MIN, f64::max);
    assert!((top - 0.5).abs() < 1e-6);
}

#[test]
fn passes_through_pins_even_past_a_bound() {
    let mut p = straight(&[3.0; 30], &start(30, 0.0, 0.0));
    p.pins = vec![None; 30];
    p.pins[15] = Some(5.0);
    p.weight = vec![2.0; 30];
    let out = minimum_curvature(&p);
    assert_eq!(out[15], 5.0);
    assert!(out[14] <= 3.0 + 1e-12 && out[14] > 2.0);
}

#[test]
fn the_gradient_sums_its_band() {
    let mut h = Banded::zero(3, 1);
    h.bands[0] = vec![2.0, 2.0, 2.0];
    h.bands[1] = vec![1.0, 1.0, 0.0];
    assert_eq!(
        gradient_at(&h, &[1.0, 0.0, 0.0], &[1.0, 2.0, 3.0], 1),
        1.0 + 4.0 + 3.0
    );
}

#[test]
fn a_row_that_keeps_flipping_stays_bound() {
    let p = straight(&[1.0; 6], &[0.0; 6]);
    let mut fixed = vec![None, None, Some(1.0), Some(-1.0), None, None];
    let mut flips = vec![0, 0, MAX_FLIPS, 0, 0, 0];
    // Row 2 wants to move in but has flipped too often; row 3's gradient pushes inward, so it is freed.
    let done = update_active_set(&p, &mut fixed, &mut flips, &[0.0; 6], |i| {
        if i == 3 { -1.0 } else { 1.0 }
    });
    assert!(!done);
    assert_eq!(fixed[2], Some(1.0));
    assert_eq!(fixed[3], None);
}
