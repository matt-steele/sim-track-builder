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

#[test]
fn a_look_key_round_trips_and_forgives_bad_input() {
    let look = GroundLook::new(GroundMaterial::Tarmac, Some([0x80, 0x10, 0xff]));
    assert_eq!(look.key(), "tarmac#8010ff");
    assert_eq!(GroundLook::from_key("tarmac#8010ff"), look);
    assert_eq!(GroundLook::from_key("scrub").key(), "scrub");
    // An unknown material is the lawn; a bad colour is none.
    assert_eq!(GroundLook::from_key("marble"), GroundLook::default());
    assert_eq!(
        GroundLook::from_key("scrub#12"),
        GroundMaterial::Scrub.into()
    );
}

#[test]
fn hex_colours_parse_and_print() {
    assert_eq!(parse_hex("0a0b0c"), Some([10, 11, 12]));
    assert_eq!(hex_of([10, 11, 12]), "0a0b0c");
    for bad in ["", "12345", "1234567", "gg0000", "+10000"] {
        assert_eq!(parse_hex(bad), None, "{bad}");
    }
}

#[test]
fn a_picked_colour_moves_the_detail_average_and_the_photo_ignores_it() {
    let average = |image: &Image| {
        let n = (image.rgba().len() / 4) as f64;
        let sum: f64 = image.rgba().chunks_exact(4).map(|p| f64::from(p[0])).sum();
        sum / n
    };
    let plain = GroundLook::from(GroundMaterial::Tarmac).detail(8);
    let red = GroundLook::new(GroundMaterial::Tarmac, Some([200, 40, 40])).detail(8);
    assert!(average(&red) > average(&plain) + 20.0);
    // The photo brings its own colour, so a pick leaves its detail as it was.
    let photo = GroundLook::new(GroundMaterial::SitePhoto, Some([200, 40, 40]));
    assert_eq!(photo.detail(8), GroundMaterial::SitePhoto.detail(8));
}

#[test]
fn the_average_colour_of_the_lawn_is_green_and_of_tarmac_is_grey() {
    let [r, g, b] = GroundMaterial::Lawn.average_colour();
    assert!(g > r && g > b, "{r} {g} {b}");
    let [r, g, b] = GroundMaterial::Tarmac.average_colour();
    assert!(r.abs_diff(g) < 30 && g.abs_diff(b) < 30, "{r} {g} {b}");
}
