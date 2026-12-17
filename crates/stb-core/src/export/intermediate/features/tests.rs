//! Tests for kerbs, walls and tree bands.

use super::*;
use crate::export::intermediate::test_support::rich;

#[test]
fn every_kerb_has_its_stations_and_the_range_it_was_built_over() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    let out = kerbs(&b.editor, &laps, &b.detail.spec).expect("kerbs");
    let doc = b.editor.document();
    // Step 1: one per kerb, in the document's order.
    assert_eq!(out.len(), doc.kerbs().len());
    assert!(!out.is_empty());
    // Step 2: each carries its id, shape and both ends.
    for (json, kerb) in out.iter().zip(doc.kerbs()) {
        assert_eq!(json["id"], kerb.id.as_str());
        assert_eq!(json["widthM"], kerb.width_m);
        assert_eq!(json["start"]["element"], kerb.start.element.as_str());
        assert_eq!(json["end"]["element"], kerb.end.element.as_str());
        assert_eq!(json["sRange"].as_array().unwrap().len(), 2);
    }
}

#[test]
fn walls_keep_their_kind_side_and_offset() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    let out = walls(&b.editor, &laps).expect("walls");
    let doc = b.editor.document();
    assert_eq!(out.len(), doc.walls().len());
    assert!(!out.is_empty());
    for (json, wall) in out.iter().zip(doc.walls()) {
        assert_eq!(json["id"], wall.id.as_str());
        assert_eq!(json["offsetM"], wall.offset_m);
        assert_eq!(json["heightM"], wall.height_m);
        let side = json["side"].as_str().unwrap();
        assert!(["left", "right"].contains(&side));
    }
}

#[test]
fn tree_bands_keep_their_rules_and_species_mix() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    let out = scenery(&b.editor, &laps).expect("scenery");
    let doc = b.editor.document();
    assert_eq!(out.len(), doc.tree_bands().len());
    assert!(!out.is_empty());
    for (json, band) in out.iter().zip(doc.tree_bands()) {
        assert_eq!(json["id"], band.id.as_str());
        assert_eq!(json["seed"], band.seed);
        assert!(json["mix"]["broadleaf"].is_number());
    }
}
