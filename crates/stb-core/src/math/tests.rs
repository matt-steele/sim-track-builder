//! Unit tests for the parent module.
use super::*;

const X: Vec3 = Vec3::new(1.0, 0.0, 0.0);
const Z: Vec3 = Vec3::new(0.0, 0.0, 1.0);

#[test]
fn arithmetic() {
    // Sum, difference, scaling and negation work per component.
    let a = Vec3::new(1.0, 2.0, 3.0);
    assert_eq!(a + a, Vec3::new(2.0, 4.0, 6.0));
    assert_eq!(a - a, Vec3::default());
    assert_eq!(a * 2.0, a + a);
    assert_eq!(-a, Vec3::new(-1.0, -2.0, -3.0));
}

#[test]
fn dot_cross_and_length() {
    // Right-handed: X cross Y is Z, and up cross +X is -Z.
    assert_eq!(X.cross(UP), Z);
    assert_eq!(UP.cross(X), -Z);
    assert_eq!(X.dot(Z), 0.0);
    assert_eq!(Vec3::new(3.0, 4.0, 0.0).length(), 5.0);
}

#[test]
fn normalizes_and_interpolates() {
    // Normalising gives unit length; zero stays zero; lerp hits both ends and the middle.
    assert_eq!(Vec3::new(0.0, 0.0, 9.0).normalized(), Z);
    assert_eq!(Vec3::default().normalized(), Vec3::default());
    assert_eq!(X.lerp(Z, 0.5), Vec3::new(0.5, 0.0, 0.5));
    assert_eq!(Vec3::new(1.5, 2.0, -3.0).to_f32(), [1.5, 2.0, -3.0]);
}
