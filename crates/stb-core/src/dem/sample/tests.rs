//! Unit tests for the parent module.
use super::*;

/// 4 by 4 values `col + 10 row`.
fn ramp() -> Vec<f32> {
    (0..4)
        .flat_map(|r| (0..4).map(move |c| (c + 10 * r) as f32))
        .collect()
}

#[test]
fn at_clamps_to_the_grid() {
    let h = ramp();
    let v = Values {
        heights: &h,
        cols: 4,
        rows: 4,
    };
    assert_eq!(v.at(2, 1), 12.0);
    assert_eq!(v.at(-3, 9), 30.0);
}

#[test]
fn sample_follows_the_spline_inside() {
    let h = ramp();
    let v = Values {
        heights: &h,
        cols: 4,
        rows: 4,
    };
    assert!((v.sample(1.5, 1.5) - 16.5).abs() < 1e-4);
    assert_eq!(v.sample(2.0, 1.0), 12.0);
    // Within the half-value border it reads the edge; beyond it, nothing.
    assert_eq!(v.sample(-0.4, 0.0), 0.0);
    assert!(v.sample(-0.6, 0.0).is_nan());
    assert!(v.sample(0.0, 3.6).is_nan());
}

#[test]
fn sample_uses_the_nearest_value_beside_a_gap() {
    let mut h = ramp();
    h[5] = f32::NAN;
    let v = Values {
        heights: &h,
        cols: 4,
        rows: 4,
    };
    // Near (1, 1), which is missing: the nearest of the others.
    assert_eq!(v.sample(1.2, 1.4), 21.0);
    assert_eq!(v.sample(1.9, 1.1), 12.0);
    let gaps = [f32::NAN; 4];
    let none = Values {
        heights: &gaps,
        cols: 2,
        rows: 2,
    };
    assert!(none.sample(0.5, 0.5).is_nan());
}

#[test]
fn fill_gaps_spreads_the_nearest_height() {
    let mut h = vec![f32::NAN, 1.0, f32::NAN, f32::NAN, f32::NAN, f32::NAN];
    assert_eq!(fill_gaps(&mut h, 3), 5);
    assert_eq!(h, [1.0; 6]);
    let mut two = vec![5.0, f32::NAN, f32::NAN, 9.0];
    assert_eq!(fill_gaps(&mut two, 4), 2);
    assert_eq!(two, [5.0, 5.0, 9.0, 9.0]);
    let mut empty = vec![f32::NAN; 3];
    assert_eq!(fill_gaps(&mut empty, 3), 0);
    assert!(empty.iter().all(|x| x.is_nan()));
}
