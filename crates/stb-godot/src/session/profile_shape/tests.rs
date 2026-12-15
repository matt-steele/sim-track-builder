//! Unit tests for the parent module.
use super::super::tests::stadium;
use super::*;

/// The stadium with one slice 100 m along the first straight; returns its id.
fn with_slice() -> (Session, String) {
    let mut s = stadium();
    let id = s
        .add_profile_slice_at(super::super::profile::tests::on_track(100.0))
        .unwrap();
    (s, id)
}

#[test]
fn presets_and_pivots_by_name() {
    // Every preset is listed and can be picked; unknown names are refused.
    let (mut s, id) = with_slice();
    let presets = Session::profile_presets();
    assert_eq!(presets[1], ("crowned", "Crowned"));
    s.set_profile_preset(&id, "camberLeft").unwrap();
    assert_eq!(s.profile_slices()[0].preset, "camberLeft");
    assert!(s.set_profile_preset(&id, "wavy").is_err());
    for name in PIVOT_NAMES {
        s.set_profile_pivot(&id, name).unwrap();
        assert_eq!(s.profile_slices()[0].pivot, name);
    }
    assert!(s.set_profile_pivot(&id, "middle").is_err());
    assert!(s.set_profile_preset("v9", "flat").is_err());
}

#[test]
fn points_and_the_curve_are_measured_from_the_pivot() {
    // Camber right pinned at the left edge: the left point is 0, the right −8%.
    let (mut s, id) = with_slice();
    s.set_profile_preset(&id, "camberRight").unwrap();
    s.set_profile_pivot(&id, "leftEdge").unwrap();
    let points = s.profile_points(&id);
    assert_eq!(points.len(), 2);
    assert!(points[0][1].abs() < 1e-12 && (points[1][1] + 0.08).abs() < 1e-12);
    let curve = s.profile_curve(&id, 5);
    assert_eq!(curve.len(), 5);
    assert!((curve[2][1] + 0.04).abs() < 1e-12);
    // Unknown slices have no points or curve.
    assert!(s.profile_points("v9").is_empty() && s.profile_curve("v9", 5).is_empty());
}

#[test]
fn point_edits_go_through_the_pivot() {
    // Setting a pinned height stores the point's own height.
    let (mut s, id) = with_slice();
    s.set_profile_pivot(&id, "leftEdge").unwrap();
    s.set_profile_point(&id, 2, 1.0, -0.05).unwrap();
    assert!((s.profile_points(&id)[2][1] + 0.05).abs() < 1e-12);
    let index = s.add_profile_point(&id, 0.5).unwrap();
    assert_eq!(index, 2);
    s.remove_profile_point(&id, index).unwrap();
    assert_eq!(s.profile_points(&id).len(), 3);
    assert!(s.set_profile_point("v9", 0, 0.0, 0.0).is_err());
    assert!(s.add_profile_point(&id, 3.0).is_err());
    assert!(s.remove_profile_point(&id, 0).is_err());
}

#[test]
fn the_default_profile_is_set_by_preset() {
    // Flat to start; a preset id afterwards; unknown ids are refused.
    let mut s = stadium();
    assert_eq!(s.default_profile(), "flat");
    s.set_default_profile("crowned").unwrap();
    assert_eq!(s.default_profile(), "crowned");
    assert!(s.set_default_profile("wavy").is_err());
    assert!(pivot_of("centre").is_ok() && preset_of("flat").is_ok());
}

#[test]
fn a_copied_curve_pastes_onto_another_slice_with_its_pivot() {
    // Nothing to paste at first; then a camber copied from one slice lands on another.
    let (mut s, id) = with_slice();
    let other = s
        .add_profile_slice_at(super::super::profile::tests::on_track(300.0))
        .unwrap();
    assert!(!s.has_profile_clipboard());
    assert!(s.paste_profile_shape(&other).is_err());
    s.set_profile_preset(&id, "camberLeft").unwrap();
    s.set_profile_pivot(&id, "leftEdge").unwrap();
    s.copy_profile_shape(&id).unwrap();
    assert!(s.has_profile_clipboard());
    s.paste_profile_shape(&other).unwrap();
    assert_eq!(s.profile_points(&other), s.profile_points(&id));
    let views = s.profile_slices();
    assert_eq!(
        (views[1].preset, views[1].pivot),
        ("camberLeft", "leftEdge")
    );
    assert!(s.copy_profile_shape("v9").is_err());
    assert!(s.paste_profile_shape("v9").is_err());
}
