//! Unit tests for the parent module.
use super::*;

#[test]
fn arithmetic_adds_subtracts_and_scales() {
    assert_eq!(add((1.0, 2.0), (3.0, 4.0)), (4.0, 6.0));
    assert_eq!(sub((3.0, 4.0), (1.0, 2.0)), (2.0, 2.0));
    assert_eq!(scale((1.0, -2.0), 2.0), (2.0, -4.0));
    assert!((dot((1.0, 2.0), (3.0, 4.0)) - 11.0).abs() < 1e-12);
}

#[test]
fn length_and_unit_agree_and_survive_zero() {
    assert!((length((3.0, 4.0)) - 5.0).abs() < 1e-12);
    let u = unit((3.0, 4.0));
    assert!((length(u) - 1.0).abs() < 1e-12);
    assert_eq!(unit((0.0, 0.0)), (0.0, 0.0));
}

#[test]
fn left_of_turns_east_to_north_and_lerp_blends() {
    assert_eq!(left_of((1.0, 0.0)), (0.0, 1.0));
    assert_eq!(lerp((0.0, 0.0), (10.0, 20.0), 0.25), (2.5, 5.0));
}
