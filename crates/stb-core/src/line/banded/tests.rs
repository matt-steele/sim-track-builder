//! Unit tests for the banded solver.

use super::*;

/// A diagonally dominant n × n matrix with `width` bands, filled from a fixed pattern.
fn matrix(n: usize, width: usize) -> Banded {
    let mut a = Banded::zero(n, width);
    for i in 0..n {
        a.bands[0][i] = 8.0 + (i as f64 * 0.37).sin();
        for k in 1..=width {
            a.bands[k][i] = ((i + 10 * k) as f64 * 0.91).cos();
        }
    }
    a
}

#[test]
fn solves_systems_of_any_band_width() {
    for n in 1..=9 {
        for width in 1..=3 {
            let a = matrix(n, width);
            let b: Vec<f64> = (0..n).map(|i| i as f64 + 1.0).collect();
            let x = a.solve(&b);
            // Multiply back by the full symmetric matrix and compare with b.
            for i in 0..n {
                let sum: f64 = (0..n).map(|k| a.entry(i, k) * x[k]).sum();
                assert!((sum - b[i]).abs() < 1e-9, "n {n} width {width} row {i}");
            }
        }
    }
}

#[test]
fn reads_zero_outside_the_bands_and_adds_symmetrically() {
    let mut a = Banded::zero(4, 1);
    assert_eq!(a.width(), 1);
    a.add(2, 1, 3.0);
    assert_eq!((a.entry(1, 2), a.entry(2, 1)), (3.0, 3.0));
    assert_eq!(a.entry(0, 3), 0.0);
}

#[test]
fn reads_the_unit_diagonal_of_the_factor() {
    assert_eq!(lower(&[5.0], 1, 0, 0), 1.0);
    assert_eq!(lower(&[5.0, 6.0], 1, 1, 1), 6.0);
}
