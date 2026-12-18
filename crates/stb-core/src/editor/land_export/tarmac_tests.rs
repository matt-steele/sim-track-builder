//! Unit tests for the land of a track whose ground material is tarmac.

use super::tests::{editor, hill, meshes};
use crate::texture::GroundMaterial;

#[test]
fn a_tarmac_ground_exports_its_land_as_tarmac_not_grass() {
    // The default lawn names the land GRASS.
    let mut ed = editor(vec![hill("t1", 150.0, -100.0, 8.0)]);
    assert!(!meshes(&ed, "GRASS").is_empty());
    assert!(meshes(&ed, "TARMAC").is_empty());
    // Choosing tarmac renames every land mesh, so AC gives it the road's grip.
    ed.set_ground_material(GroundMaterial::Tarmac, 0).unwrap();
    assert!(!meshes(&ed, "TARMAC").is_empty());
    assert!(meshes(&ed, "GRASS").is_empty());
}
