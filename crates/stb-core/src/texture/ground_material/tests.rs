//! Unit tests for the ground material choice.

use super::*;

#[test]
fn the_default_is_the_lawn_the_export_always_had() {
    assert_eq!(GroundMaterial::default(), GroundMaterial::Lawn);
    assert_eq!(
        GroundMaterial::Lawn.library_texture(),
        Some(LibraryTexture::Grass)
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
    assert_eq!(GroundMaterial::from_id("marble"), None);
}

#[test]
fn every_material_has_a_label_and_its_own_library_texture() {
    let mut files = Vec::new();
    for material in GroundMaterial::ALL {
        assert!(!material.label().is_empty(), "{material:?}");
        if let Some(texture) = material.library_texture() {
            files.push(texture.file_name());
        }
    }
    files.sort_unstable();
    files.dedup();
    // Every material but the site photo has one, and no two share a file.
    assert_eq!(files.len(), GroundMaterial::ALL.len() - 1);
}

#[test]
fn the_site_photo_brings_its_own_colour_over_a_grey_lawn_pattern() {
    assert!(GroundMaterial::SitePhoto.needs_photo());
    assert!(!GroundMaterial::Lawn.needs_photo());
    assert_eq!(GroundMaterial::SitePhoto.library_texture(), None);
    // Its detail is the lawn's pattern in grey, so it does not tint the photo.
    let lawn = flatten(&LibraryTexture::Grass.square(8));
    assert_eq!(GroundMaterial::SitePhoto.detail(8), neutral(&lawn));
    assert!(
        GroundMaterial::SitePhoto
            .detail(8)
            .rgba()
            .chunks_exact(4)
            .all(|p| p[0] == p[1] && p[1] == p[2])
    );
    assert_eq!(
        GroundMaterial::Scrub.detail(8),
        flatten(&LibraryTexture::Scrub.square(8))
    );
}

#[test]
fn only_tarmac_lays_the_land_as_tarmac() {
    for material in GroundMaterial::ALL {
        let expected = if material == GroundMaterial::Tarmac {
            Surface::Tarmac
        } else {
            Surface::Grass
        };
        assert_eq!(material.land_surface(), expected, "{material:?}");
    }
}
