//! Unit tests for the bridge description.

use super::*;

#[test]
fn the_default_bridge_has_a_deck_parapets_and_abutments_but_no_piers() {
    let b = Bridge::default();
    assert!(b.deck_thickness_m > 0.0 && b.parapet_height_m > 0.0 && b.abutment_m > 0.0);
    assert_eq!(b.pier_spacing_m, 0.0);
}

#[test]
fn an_empty_saved_bridge_reads_as_the_default() {
    let b: Bridge = serde_json::from_str("{}").unwrap();
    assert_eq!(b, Bridge::default());
    let b: Bridge = serde_json::from_str(r#"{"parapetHeightM": 0.5}"#).unwrap();
    assert_eq!(b.parapet_height_m, 0.5);
    assert_eq!(b.deck_thickness_m, DEFAULT_DECK_THICKNESS_M);
}
