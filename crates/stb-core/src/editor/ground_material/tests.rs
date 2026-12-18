//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::photo::ImageAsset;
use crate::pit::test_support::{ids, stadium_spec};
use crate::texture::{Image, encode_png};

/// The stadium document with the default settings.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

#[test]
fn take_reads_a_known_id_and_leaves_anything_else_as_an_extra() {
    let mut extras = Map::new();
    extras.insert(GROUND_MATERIAL_FIELD.to_owned(), json!("dry_dirt"));
    assert_eq!(take_ground_material(&mut extras), GroundMaterial::DryDirt);
    assert!(!extras.contains_key(GROUND_MATERIAL_FIELD));
    assert_eq!(take_ground_material(&mut Map::new()), GroundMaterial::Lawn);
    for bad in [json!("marble"), json!(3)] {
        let mut extras = Map::new();
        extras.insert(GROUND_MATERIAL_FIELD.to_owned(), bad.clone());
        assert_eq!(take_ground_material(&mut extras), GroundMaterial::Lawn);
        assert_eq!(extras[GROUND_MATERIAL_FIELD], bad);
    }
}

#[test]
fn the_document_starts_on_lawn_and_takes_a_new_material() {
    let mut doc = document();
    assert_eq!(doc.ground_material(), GroundMaterial::Lawn);
    doc.set_ground_material(GroundMaterial::Scrub);
    assert_eq!(doc.ground_material(), GroundMaterial::Scrub);
}

#[test]
fn only_a_chosen_material_is_saved_and_it_opens_again() {
    let mut save = Map::new();
    document().write_ground_material(&mut save);
    assert!(save.is_empty());
    let mut doc = document();
    doc.set_ground_material(GroundMaterial::DryDirt);
    let text = doc.to_file_text("t", "2026-12-16T00:00:00Z");
    assert_eq!(
        open_file(&text).unwrap().ground_material(),
        GroundMaterial::DryDirt
    );
}

#[test]
fn with_ground_material_puts_the_choice_in_the_export_spec() {
    let mut doc = document();
    doc.set_ground_material(GroundMaterial::Scrub);
    let spec = doc.with_ground_material(ExportSpec::new("t"));
    assert_eq!(spec.ground_material, GroundMaterial::Scrub);
}

#[test]
fn a_pick_is_one_undo_step_and_changes_no_layout() {
    let mut ed = Editor::default();
    ed.open(document(), 0).unwrap();
    let samples = ed.layout().samples.clone();
    ed.set_ground_material(GroundMaterial::DryDirt, 1_000)
        .unwrap();
    ed.set_ground_material(GroundMaterial::Scrub, 1_100)
        .unwrap();
    assert_eq!(ed.document().ground_material(), GroundMaterial::Scrub);
    assert_eq!(ed.layout().samples, samples);
    assert!(ed.undo());
    assert_eq!(ed.document().ground_material(), GroundMaterial::Lawn);
}

/// A small PNG photo, left half dark and right half light.
fn photo_asset() -> ImageAsset {
    let data = (0..8 * 8)
        .flat_map(|i| {
            if i % 8 < 4 {
                [40, 90, 40, 255]
            } else {
                [200, 190, 150, 255]
            }
        })
        .collect();
    let png = encode_png(&Image::new(8, 8, data).unwrap()).unwrap();
    ImageAsset::from_bytes("image/png", &png).unwrap()
}

/// The stadium document with a background photo on the site photo ground.
fn with_site_photo() -> Document {
    let mut doc = document();
    doc.set_photo(photo_asset(), 1.0, None).unwrap();
    doc.set_ground_material(GroundMaterial::SitePhoto);
    doc
}

#[test]
fn the_site_photo_needs_a_readable_photo_to_be_chosen() {
    let mut ed = Editor::default();
    ed.open(document(), 0).unwrap();
    // No photo: refused, and the ground is untouched.
    let error = ed
        .set_ground_material(GroundMaterial::SitePhoto, 1_000)
        .unwrap_err();
    assert!(error.to_string().contains("background photo"), "{error}");
    assert_eq!(ed.document().ground_material(), GroundMaterial::Lawn);
    // A photo whose bytes are not an image does not count either.
    let junk = ImageAsset::from_bytes("image/jpeg", &[1, 2, 3]).unwrap();
    let mut doc = document();
    doc.set_photo(junk, 1.0, None).unwrap();
    ed.open(doc, 0).unwrap();
    assert!(
        ed.set_ground_material(GroundMaterial::SitePhoto, 0)
            .is_err()
    );
    // A good photo: accepted.
    let mut doc = document();
    doc.set_photo(photo_asset(), 1.0, None).unwrap();
    ed.open(doc, 0).unwrap();
    ed.set_ground_material(GroundMaterial::SitePhoto, 0)
        .unwrap();
    assert_eq!(ed.document().ground_material(), GroundMaterial::SitePhoto);
}

#[test]
fn the_export_spec_carries_the_photo_for_the_site_photo_ground() {
    let spec = with_site_photo().with_ground_material(ExportSpec::new("t"));
    assert_eq!(spec.ground_material, GroundMaterial::SitePhoto);
    assert!(spec.land_photo.is_some());
    // Other materials leave the photo out even when the track has one.
    let mut doc = with_site_photo();
    doc.set_ground_material(GroundMaterial::Scrub);
    let spec = doc.with_ground_material(ExportSpec::new("t"));
    assert!(spec.land_photo.is_none());
}

#[test]
fn a_site_photo_that_lost_its_photo_exports_the_lawn() {
    let mut doc = with_site_photo();
    doc.remove_photo().unwrap();
    assert_eq!(doc.ground_material(), GroundMaterial::SitePhoto);
    let spec = doc.with_ground_material(ExportSpec::new("t"));
    assert_eq!(spec.ground_material, GroundMaterial::Lawn);
    assert!(spec.land_photo.is_none());
}

#[test]
fn the_site_photo_choice_survives_save_and_open() {
    let text = with_site_photo().to_file_text("t", "2026-12-16T00:00:00Z");
    let reopened = open_file(&text).unwrap();
    assert_eq!(reopened.ground_material(), GroundMaterial::SitePhoto);
    assert!(reopened.site_photo().is_some());
}

#[test]
fn take_colour_reads_six_hex_digits_and_leaves_anything_else_as_an_extra() {
    let mut extras = Map::new();
    extras.insert(GROUND_COLOUR_FIELD.to_owned(), json!("102030"));
    assert_eq!(take_ground_colour(&mut extras), Some([16, 32, 48]));
    assert!(!extras.contains_key(GROUND_COLOUR_FIELD));
    assert_eq!(take_ground_colour(&mut Map::new()), None);
    for bad in [json!("12"), json!(7)] {
        let mut extras = Map::new();
        extras.insert(GROUND_COLOUR_FIELD.to_owned(), bad.clone());
        assert_eq!(take_ground_colour(&mut extras), None);
        assert_eq!(extras[GROUND_COLOUR_FIELD], bad);
    }
}

#[test]
fn a_picked_colour_saves_exports_and_clears_with_one_undo_step() {
    let mut ed = Editor::default();
    ed.open(document(), 0).unwrap();
    assert_eq!(ed.document().ground_colour(), None);
    // Picks close together are one undo step.
    ed.set_ground_colour(Some([1, 2, 3]), 10).unwrap();
    ed.set_ground_colour(Some([9, 8, 7]), 20).unwrap();
    assert_eq!(ed.document().ground_colour(), Some([9, 8, 7]));
    // It is saved, reopened and carried to the export.
    let text = ed.document().to_file_text("t", "2026-12-18T00:00:00Z");
    let reopened = open_file(&text).unwrap();
    assert_eq!(reopened.ground_colour(), Some([9, 8, 7]));
    let spec = reopened.with_ground_material(ExportSpec::new("t"));
    assert_eq!(spec.ground_look().colour, Some([9, 8, 7]));
    // An untouched track writes no field; clearing goes back to the material's own.
    assert!(ed.undo());
    assert_eq!(ed.document().ground_colour(), None);
    assert!(
        !ed.document()
            .to_file_text("t", "x")
            .contains(GROUND_COLOUR_FIELD)
    );
}
