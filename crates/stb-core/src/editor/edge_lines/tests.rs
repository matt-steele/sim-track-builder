//! Unit tests for the parent module.
use std::path::Path;

use serde_json::json;

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::pit::test_support::{ids, stadium_spec};

/// The stadium document with the default settings.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

#[test]
fn take_reads_a_boolean_and_leaves_anything_else_as_an_extra() {
    let mut extras = Map::new();
    extras.insert(EDGE_LINES_FIELD.to_owned(), json!(false));
    assert!(!take_edge_lines(&mut extras));
    assert!(!extras.contains_key(EDGE_LINES_FIELD));
    assert_eq!(take_edge_lines(&mut Map::new()), EDGE_LINES_DEFAULT);
    let mut extras = Map::new();
    extras.insert(EDGE_LINES_FIELD.to_owned(), json!("no"));
    assert_eq!(take_edge_lines(&mut extras), EDGE_LINES_DEFAULT);
    assert_eq!(extras[EDGE_LINES_FIELD], json!("no"));
}

#[test]
fn the_line_is_on_by_default_and_can_be_turned_off() {
    let mut doc = document();
    assert!(doc.edge_lines());
    doc.set_edge_lines(false);
    assert!(!doc.edge_lines());
}

#[test]
fn only_a_track_without_the_line_saves_the_field_and_it_opens_again() {
    let mut save = Map::new();
    document().write_edge_lines(&mut save);
    assert!(save.is_empty());
    let mut doc = document();
    doc.set_edge_lines(false);
    let text = doc.to_file_text("t", "2026-12-16T00:00:00Z");
    assert!(!open_file(&text).unwrap().edge_lines());
}

#[test]
fn with_edge_lines_puts_the_choice_in_the_export_spec() {
    let mut doc = document();
    assert!(doc.with_edge_lines(ExportSpec::new("t")).scene.edge_lines);
    doc.set_edge_lines(false);
    assert!(!doc.with_edge_lines(ExportSpec::new("t")).scene.edge_lines);
}

#[test]
fn a_toggle_is_one_undo_step_and_changes_no_layout() {
    let mut ed = Editor::default();
    ed.open(document(), 0).unwrap();
    let samples = ed.layout().samples.clone();
    ed.set_edge_lines(false, 1_000).unwrap();
    ed.set_edge_lines(true, 1_100).unwrap();
    ed.set_edge_lines(false, 1_200).unwrap();
    assert!(!ed.document().edge_lines());
    assert_eq!(ed.layout().samples, samples);
    assert!(ed.undo());
    assert!(ed.document().edge_lines());
}

#[test]
fn a_built_export_paints_the_line_only_when_it_is_on() {
    let mut ed = Editor::default();
    ed.open(document(), 0).unwrap();
    // The scene's `.kn5` names its materials, so the white paint's name is in its bytes.
    let paint_meshes = |ed: &Editor| {
        let built = ed.build_export(&ExportSpec::new("t")).unwrap();
        built.files.files.iter().any(|f| {
            Path::new(&f.path).extension().is_some_and(|e| e == "kn5")
                && f.bytes
                    .windows(b"paint_white".len())
                    .any(|w| w == b"paint_white")
        })
    };
    assert!(paint_meshes(&ed));
    ed.set_edge_lines(false, 1).unwrap();
    assert!(!paint_meshes(&ed));
}

#[test]
fn with_look_sets_the_ground_material_and_the_edge_line() {
    let mut doc = document();
    doc.set_edge_lines(false);
    doc.set_ground_material(crate::texture::GroundMaterial::Scrub);
    let spec = doc.with_look(ExportSpec::new("t"));
    assert!(!spec.scene.edge_lines);
    assert_eq!(spec.ground_material, crate::texture::GroundMaterial::Scrub);
}
