//! Tests for the number helpers.

use super::*;
use crate::math::Vec3;
use crate::pit::Side;

#[test]
fn rounds_to_the_given_decimals() {
    assert!((round(1.234_567, 3) - 1.235).abs() < 1e-12);
    assert!((round(-0.000_04, 4) - 0.0).abs() < 1e-12);
}

#[test]
fn builds_triples_with_the_decimals_asked_for() {
    assert_eq!(
        vec3([1.234_56, 2.0, -3.987_65], 2),
        json!([1.23, 2.0, -3.99])
    );
}

#[test]
fn a_core_point_is_rounded_as_a_position() {
    let v = Vec3 {
        x: 1.000_049,
        y: 2.0,
        z: 3.0,
    };
    assert_eq!(point(v), json!([1.0, 2.0, 3.0]));
}

#[test]
fn enums_keep_their_saved_names() {
    assert_eq!(name_of(&Side::Left), json!("left"));
}
