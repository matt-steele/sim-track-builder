//! Unit tests for the uniform cubic B-spline.

use super::*;

#[test]
fn passes_through_the_first_and_last_values() {
    let values = [3.0, 7.0, -2.0, 5.0];
    assert!((evaluate(&values, 0.0).v - 3.0).abs() < 1e-12);
    assert!((evaluate(&values, 3.0).v - 5.0).abs() < 1e-12);
    // Past either end the parameter is clamped.
    assert_eq!(evaluate(&values, -1.0), evaluate(&values, 0.0));
    assert_eq!(evaluate(&values, 9.0), evaluate(&values, 3.0));
}

#[test]
fn reproduces_a_straight_line_exactly() {
    let values = [0.0, 2.0, 4.0, 6.0, 8.0];
    for u in [0.0, 0.3, 1.7, 2.5, 4.0] {
        let s = evaluate(&values, u);
        assert!((s.v - 2.0 * u).abs() < 1e-12);
        assert!((s.d1 - 2.0).abs() < 1e-12);
        assert!(s.d2.abs() < 1e-12);
    }
    // Two values make one straight segment.
    assert!((evaluate(&[1.0, 3.0], 0.5).v - 2.0).abs() < 1e-12);
}

#[test]
fn has_continuous_slope_and_curvature_across_segments() {
    let values = [0.0, 5.0, -3.0, 8.0, 1.0, 4.0];
    for k in 1..=4 {
        let (before, after) = (
            evaluate(&values, f64::from(k) - 1e-9),
            evaluate(&values, f64::from(k) + 1e-9),
        );
        assert!((after.d1 - before.d1).abs() < 1e-6);
        assert!((after.d2 - before.d2).abs() < 1e-5);
    }
}

#[test]
fn reflects_past_both_ends() {
    let values = [1.0, 2.0, 4.0];
    assert_eq!(reflected(&values, -1), 0.0);
    assert_eq!(reflected(&values, 3), 6.0);
    assert_eq!(reflected(&values, 1), 2.0);
}
