//! Unit tests for the parent module.
use super::super::tests::stadium;

#[test]
fn a_preset_is_applied_to_an_element_with_ramps() {
    let mut s = stadium();
    assert_eq!(
        s.apply_profile_to_element(1, "camberLeft", 30.0).unwrap(),
        4
    );
    assert_eq!(s.profile_slices().len(), 4);
    assert!(s.apply_profile_to_element(9, "crowned", 0.0).is_err());
    assert!(s.apply_profile_to_element(1, "nope", 0.0).is_err());
    assert!(s.apply_profile_to_element(1, "crowned", -5.0).is_err());
}

#[test]
fn only_corners_are_cambered() {
    let mut s = stadium();
    assert!(s.camber_corner(0, 10.0).is_err());
    assert!(s.camber_corner(9, 10.0).is_err());
    assert!(s.camber_corner(1, 10.0).unwrap() >= 2);
    assert!(
        s.profile_slices()
            .iter()
            .any(|v| v.preset.starts_with("camber"))
    );
}
