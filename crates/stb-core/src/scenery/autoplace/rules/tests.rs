//! Unit tests for the parent module.
use super::*;

#[test]
fn every_rule_has_a_kind_category_and_name() {
    for rule in Rule::ALL {
        assert_eq!(rule.category(), rule.kind().category());
        assert!(!rule.name().is_empty());
    }
    assert_eq!(Rule::Tecpro.kind(), StructureKind::TyreStack);
    assert_eq!(Rule::LightPole.category(), DecorCategory::Lighting);
}

#[test]
fn rules_are_placed_boards_before_poles_and_without_repeats() {
    let mut sorted = Rule::ALL;
    sorted.sort();
    assert_eq!(sorted, Rule::ALL);
    assert!(Rule::BrakingBoard < Rule::LightPole);
}

#[test]
fn default_rules_follow_the_former_placement_file() {
    let rules = PlacementRules::default();
    assert_eq!(rules.board.distances_m, vec![300.0, 200.0, 100.0]);
    assert!((rules.marshal.spacing_m - 250.0).abs() < 1e-12);
    assert_eq!(rules.cone.per_post, 2);
    assert!(rules.hoarding.width_m < rules.hoarding.spacing_m);
}
