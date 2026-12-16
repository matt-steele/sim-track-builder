//! Unit tests for the parent module.
use super::*;

#[test]
fn names_labels_and_indexes_round_trip() {
    for (i, species) in TreeSpecies::ALL.into_iter().enumerate() {
        assert_eq!(TreeSpecies::from_name(species.name()), Some(species));
        assert!(!species.label().is_empty());
        assert_eq!(species.index(), i);
    }
    assert_eq!(TreeSpecies::from_name("palm"), None);
}

#[test]
fn heights_and_widths_are_sensible() {
    for species in TreeSpecies::ALL {
        let (low, high) = species.height_range_m();
        assert!(0.0 < low && low < high, "{species:?}");
        assert!(species.width_ratio() > 0.0);
    }
    // A shrub is lower than any tree, a cypress narrower.
    assert!(TreeSpecies::Shrub.height_range_m().1 < TreeSpecies::Broadleaf.height_range_m().0);
    assert!(TreeSpecies::Cypress.width_ratio() < TreeSpecies::Broadleaf.width_ratio());
}

#[test]
fn species_save_camel_case() {
    let text = serde_json::to_string(&TreeSpecies::Broadleaf).unwrap();
    assert_eq!(text, "\"broadleaf\"");
}
