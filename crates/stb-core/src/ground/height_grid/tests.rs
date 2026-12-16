//! Unit tests for the parent module.
use super::*;

/// A 4 by 4 grid at 10 m from (100, 200) whose height is `x + 2 y` in node units.
fn ramp() -> HeightGrid {
    let heights: Vec<f32> = (0..4)
        .flat_map(|r| (0..4).map(move |c| (c + 2 * r) as f32))
        .collect();
    HeightGrid::from_heights((100.0, 200.0), 10.0, (4, 4), &heights)
}

#[test]
fn weights_sum_to_one_and_hit_the_nodes() {
    for t in [0.0, 0.25, 0.5, 0.9, 1.0] {
        let w = catmull_rom_weights(t);
        assert!((w.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    }
    assert_eq!(catmull_rom_weights(0.0), [0.0, 1.0, 0.0, 0.0]);
    assert_eq!(catmull_rom_weights(1.0), [0.0, 0.0, 1.0, 0.0]);
}

#[test]
fn quantise_keeps_heights_within_half_a_level() {
    let heights = [10.0_f32, 12.5, 1010.0, 400.25];
    let (low, step, levels) = quantise(&heights);
    assert_eq!(low, 10.0);
    assert!((step - 1000.0 / 65535.0).abs() < 1e-12);
    for (h, l) in heights.iter().zip(&levels) {
        assert!((low + step * f64::from(*l) - f64::from(*h)).abs() <= step / 2.0 + 1e-9);
    }
    assert_eq!(quantise(&[5.0, 5.0]), (5.0, 0.0, vec![0, 0]));
    assert_eq!(quantise(&[]), (0.0, 0.0, vec![]));
}

#[test]
fn nodes_read_back_and_clamp_at_the_edge() {
    let g = ramp();
    assert!((g.node(2, 1) - 4.0).abs() < 1e-3);
    assert!((g.node(-5, 0) - 0.0).abs() < 1e-3);
    assert!((g.node(9, 9) - 9.0).abs() < 1e-3);
}

#[test]
fn heights_pass_through_nodes_and_follow_a_ramp_between() {
    let g = ramp();
    // On a node, between nodes (a ramp is reproduced exactly away from the edge), past
    // the edge, and in an edge cell, where the edge repeats outwards.
    assert!((g.height_at((120.0, 210.0)) - 4.0).abs() < 1e-3);
    assert!((g.height_at((115.0, 215.0)) - 4.5).abs() < 1e-3);
    assert!((g.height_at((0.0, 0.0)) - 0.0).abs() < 1e-3);
    assert!((g.height_at((1000.0, 1000.0)) - 9.0).abs() < 1e-3);
    let edge = g.height_at((115.0, 205.0));
    assert!(edge > 2.0 && edge < 2.5);
}

#[test]
fn height_range_bounds_the_spline() {
    let g = ramp();
    let (low, high) = g.height_range();
    assert!(low < 0.0 && high > 9.0);
    for k in 0..40 {
        let h = g.height_at((100.0 + f64::from(k), 200.0 + f64::from(k) * 0.5));
        assert!((low..=high).contains(&h));
    }
}

#[test]
fn check_refuses_bad_grids() {
    let ok = ramp();
    let range = (1.0, 100.0);
    assert_eq!(ok.check(50_000.0, range), Ok(()));
    let mut short = ok.clone();
    short.levels.pop();
    assert!(short.check(50_000.0, range).is_err());
    let mut thin = ok.clone();
    thin.rows = 1;
    thin.levels.truncate(4);
    assert!(thin.check(50_000.0, range).is_err());
    let mut fine = ok.clone();
    fine.spacing_m = 0.5;
    assert!(fine.check(50_000.0, range).is_err());
    let mut far = ok.clone();
    far.origin.0 = 60_000.0;
    assert!(far.check(50_000.0, range).is_err());
    let mut broken = ok.clone();
    broken.step_m = f64::NAN;
    assert!(broken.check(50_000.0, range).is_err());
    let mut wide = ok;
    wide.cols = usize::MAX;
    assert!(wide.check(50_000.0, range).is_err());
}

#[test]
fn height_range_holds_over_a_checkerboard() {
    // Alternating heights are the spline's worst case.
    let heights: Vec<f32> = (0..6)
        .flat_map(|r| (0..6).map(move |c| ((c + r) % 2) as f32 * 10.0))
        .collect();
    let g = HeightGrid::from_heights((0.0, 0.0), 4.0, (6, 6), &heights);
    let (low, high) = g.height_range();
    for i in 0..=80 {
        for j in 0..=80 {
            let h = g.height_at((f64::from(i) * 0.25, f64::from(j) * 0.25));
            assert!((low..=high).contains(&h), "{h} outside {low}..{high}");
        }
    }
}
