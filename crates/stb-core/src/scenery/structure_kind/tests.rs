//! Unit tests for the parent module.
use super::*;

#[test]
fn names_round_trip_and_are_distinct() {
    for kind in StructureKind::ALL {
        assert_eq!(StructureKind::from_name(kind.name()), Some(kind));
        assert!(!kind.label().is_empty());
    }
    assert_eq!(StructureKind::from_name("castle"), None);
    let mut names: Vec<_> = StructureKind::ALL.iter().map(|k| k.name()).collect();
    names.dedup();
    assert_eq!(names.len(), StructureKind::ALL.len());
}

#[test]
fn saved_name_matches_the_serde_name() {
    for kind in StructureKind::ALL {
        let json = serde_json::to_string(&kind).unwrap();
        assert_eq!(json, format!("\"{}\"", kind.name()));
    }
}

#[test]
fn every_default_size_is_positive() {
    for kind in StructureKind::ALL {
        let s = kind.default_size();
        assert!(s.width_m > 0.0 && s.depth_m > 0.0 && s.height_m > 0.0);
    }
}

#[test]
fn every_kind_has_a_category_that_lists_it() {
    for kind in StructureKind::ALL {
        assert!(kind.category().kinds().contains(&kind));
    }
}

#[test]
fn categories_name_themselves_and_custom_holds_the_custom_kind() {
    for category in DecorCategory::ALL {
        assert!(!category.name().is_empty() && !category.label().is_empty());
    }
    assert_eq!(DecorCategory::Custom.kinds(), [StructureKind::Custom]);
    assert_eq!(DecorCategory::Structures.kinds().len(), 4);
}

#[test]
fn only_signs_have_a_face() {
    assert!(StructureKind::BrakingBoard.has_face());
    assert!(!StructureKind::Grandstand.has_face());
    assert!(!StructureKind::Cone.has_face());
}
