//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::pit::test_support::{ids, stadium_spec};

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
    for bad in [json!("tarmac"), json!(3)] {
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
