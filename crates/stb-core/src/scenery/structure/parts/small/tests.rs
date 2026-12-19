//! Unit tests for the parent module.
use super::*;

/// A structure of `kind` at the origin with its default size.
fn item(kind: StructureKind) -> Structure {
    Structure::new("s1", kind, 0.0, 0.0)
}

#[test]
fn a_board_is_a_post_under_a_board() {
    let b = boxes(&item(StructureKind::BrakingBoard));
    assert_eq!(b.len(), 2);
    assert!((b[0].y.1 - b[1].y.0).abs() < 1e-12);
    assert!(b[0].u.1 < b[1].u.1);
}

#[test]
fn a_banner_hangs_in_the_upper_half() {
    let s = item(StructureKind::Banner);
    let b = boxes(&s);
    assert_eq!(b.len(), 1);
    assert!((b[0].y.0 - s.height_m * BANNER_DROP_SHARE).abs() < 1e-12);
    assert!((b[0].y.1 - s.height_m).abs() < 1e-12);
}

#[test]
fn a_light_pole_has_a_pole_and_an_arm_at_its_top() {
    let s = item(StructureKind::LightPole);
    let b = boxes(&s);
    assert_eq!(b.len(), 2);
    assert!((b[0].y.1 - s.height_m).abs() < 1e-12);
    assert!((b[1].y.1 - s.height_m).abs() < 1e-12);
    assert!(b[1].u.1 > b[0].u.1);
}

#[test]
fn the_other_small_kinds_are_one_solid_box() {
    for kind in [
        StructureKind::Hoarding,
        StructureKind::MarshalPost,
        StructureKind::Cone,
        StructureKind::TyreStack,
    ] {
        let s = item(kind);
        let b = boxes(&s);
        assert_eq!(b.len(), 1, "{kind:?}");
        assert!((b[0].y.1 - s.height_m).abs() < 1e-12);
    }
}
