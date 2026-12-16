//! Unit tests for the ground material choice.

use super::*;

#[test]
fn the_default_is_the_lawn_the_export_always_had() {
    assert_eq!(GroundMaterial::default(), GroundMaterial::Lawn);
    assert_eq!(
        GroundMaterial::Lawn.library_texture(),
        LibraryTexture::Grass
    );
}

#[test]
fn ids_are_unique_and_round_trip() {
    for material in GroundMaterial::ALL {
        assert_eq!(GroundMaterial::from_id(material.id()), Some(material));
    }
    let mut ids: Vec<_> = GroundMaterial::ALL.iter().map(|m| m.id()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), GroundMaterial::ALL.len());
    assert_eq!(GroundMaterial::from_id("tarmac"), None);
}

#[test]
fn every_material_has_a_label_and_its_own_library_texture() {
    let mut files = Vec::new();
    for material in GroundMaterial::ALL {
        assert!(!material.label().is_empty(), "{material:?}");
        files.push(material.library_texture().file_name());
    }
    files.sort_unstable();
    files.dedup();
    assert_eq!(files.len(), GroundMaterial::ALL.len());
}
