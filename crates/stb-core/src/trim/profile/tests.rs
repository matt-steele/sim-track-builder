//! Unit tests for the parent module.
use super::*;

#[test]
fn no_points_means_no_trim() {
    let p = TrimProfile::new(&[], 1000.0, true);
    assert_eq!((p.at(0.0), p.at(500.0)), (0.0, 0.0));
}

#[test]
fn one_point_is_a_local_bulge_that_fades_out() {
    let p = TrimProfile::new(&[(500.0, 2.0)], 2000.0, false);
    assert!((p.at(500.0) - 2.0).abs() < 1e-9);
    assert!(p.at(500.0 + FADE_M / 2.0) > 0.0);
    assert!(p.at(500.0 + FADE_M / 2.0) < 2.0);
    assert_eq!(p.at(500.0 + FADE_M + 1.0), 0.0);
    assert_eq!(p.at(0.0), 0.0);
}

#[test]
fn near_points_are_joined_and_far_points_are_separate() {
    let near = TrimProfile::new(&[(500.0, 2.0), (530.0, 2.0)], 2000.0, false);
    assert!((near.at(515.0) - 2.0).abs() < 1e-6, "{}", near.at(515.0));
    let far = TrimProfile::new(&[(500.0, 2.0), (700.0, 2.0)], 2000.0, false);
    assert_eq!(far.at(600.0), 0.0);
}

#[test]
fn the_curve_never_overshoots_its_points() {
    let p = TrimProfile::new(&[(500.0, 1.0), (520.0, -1.0), (540.0, 2.0)], 2000.0, false);
    for k in 0..=1000 {
        let v = p.at(450.0 + f64::from(k) * 0.2);
        assert!((-1.0 - 1e-9..=2.0 + 1e-9).contains(&v), "{v}");
    }
}

#[test]
fn on_a_circuit_a_point_fades_across_the_start_line() {
    let p = TrimProfile::new(&[(5.0, 2.0)], 1000.0, true);
    assert!(p.at(995.0) > 0.0, "{}", p.at(995.0));
    assert!((p.at(5.0) - 2.0).abs() < 1e-9);
    // Two points either side of the start line join across it.
    let join = TrimProfile::new(&[(990.0, 2.0), (10.0, 2.0)], 1000.0, true);
    assert!((join.at(0.0) - 2.0).abs() < 1e-6);
}

#[test]
fn a_repeated_place_is_one_knot() {
    let p = TrimProfile::new(&[(100.0, 1.0), (100.0, 2.0)], 1000.0, false);
    assert!((p.at(100.0) - 1.0).abs() < 1e-9);
}
