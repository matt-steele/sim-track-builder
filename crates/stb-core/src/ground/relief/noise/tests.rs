//! Unit tests for the parent module.
use super::*;

#[test]
fn corner_hash_depends_on_every_input() {
    // Changing any one input changes the hash; the same inputs repeat it.
    let base = corner_hash(3, -7, 11);
    assert_eq!(base, corner_hash(3, -7, 11));
    assert_ne!(base, corner_hash(4, -7, 11));
    assert_ne!(base, corner_hash(3, -6, 11));
    assert_ne!(base, corner_hash(3, -7, 12));
}

#[test]
fn corner_gradients_are_unit_length_and_varied() {
    // Every gradient is a unit vector, and they point all round the circle.
    let mut quadrants = [0_u32; 4];
    for ix in -20..20 {
        for iy in -20..20 {
            let (gx, gy) = corner_gradient(ix, iy, 5);
            assert!((gx.hypot(gy) - 1.0).abs() < 1e-12);
            quadrants[usize::from(gx < 0.0) * 2 + usize::from(gy < 0.0)] += 1;
        }
    }
    assert!(quadrants.iter().all(|n| *n > 300), "{quadrants:?}");
}

#[test]
fn fade_runs_from_zero_to_one_flat_at_both_ends() {
    // Ends, middle and the zero slope at both ends.
    assert_eq!(fade(0.0), 0.0);
    assert_eq!(fade(1.0), 1.0);
    assert!((fade(0.5) - 0.5).abs() < 1e-12);
    assert!(fade(1e-3) < 1e-8 && 1.0 - fade(1.0 - 1e-3) < 1e-8);
}

#[test]
fn noise_is_zero_on_corners_bounded_and_continuous() {
    // Zero on lattice corners; within the peak; no jump across a cell edge.
    assert_eq!(gradient_noise(4.0, -2.0, 9), 0.0);
    let mut largest: f64 = 0.0;
    for i in 0..300_u32 {
        for j in 0..300_u32 {
            let (x, y) = (f64::from(i) * 0.037 - 5.0, f64::from(j) * 0.041 - 6.0);
            largest = largest.max(gradient_noise(x, y, 2).abs());
        }
    }
    assert!(largest <= NOISE_PEAK && largest > 0.3, "{largest}");
    let edge = gradient_noise(2.0 - 1e-9, 0.3, 2) - gradient_noise(2.0 + 1e-9, 0.3, 2);
    assert!(edge.abs() < 1e-7);
}

#[test]
fn the_gradient_table_is_unit_vectors_evenly_round_the_circle() {
    // Each entry is a unit vector 22.5 degrees on from the one before.
    let step = std::f64::consts::TAU / 16.0;
    for (k, (x, y)) in GRADIENTS.iter().enumerate() {
        assert!((x.hypot(*y) - 1.0).abs() < 1e-15);
        let angle = f64::from(u32::try_from(k).unwrap()) * step;
        assert!((x - angle.cos()).abs() < 1e-15 && (y - angle.sin()).abs() < 1e-15);
    }
}
