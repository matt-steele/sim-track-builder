//! Golden tests for the track's ground material (T-216) on Cholla Ridge, the desert
//! track it was made for (the background photo left out of the fixture): every material
//! exports, passes the validator with the warnings the lawn gives, and stays the same
//! size, so the texture budget (T-201) holds whichever ground a track picks.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, write_files};
use stb_core::texture::GroundMaterial;

#[allow(
    dead_code,
    reason = "shared by several test files, each uses part of it"
)]
mod common;
use common::{PIT_EXPORT_WARNINGS, TEXTURE_SIDE, assert_warnings, validate};

/// Cholla Ridge as saved, without its photo.
const CHOLLA: &str = include_str!("fixtures/cholla-pit-circuit.stbtrack");

/// Cholla Ridge on `ground`, exported and validated against the lawn's warnings; returns
/// the size of the exported `.kn5` in bytes.
fn export_on(ground: GroundMaterial) -> u64 {
    // Step 1: open the track, choose the ground and export it small.
    let mut editor = Editor::default();
    editor.open(open_file(CHOLLA).unwrap(), 0).unwrap();
    editor.set_ground_material(ground, 0).unwrap();
    let mut spec = ExportSpec::new("cholla");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    // Step 2: write it, validate it and measure the model.
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    assert_warnings(&validate(&folder), &PIT_EXPORT_WARNINGS);
    std::fs::metadata(folder.join("cholla.kn5")).unwrap().len()
}

#[test]
fn every_ground_material_exports_clean_and_at_the_same_size() {
    let sizes: Vec<u64> = GroundMaterial::ALL.into_iter().map(export_on).collect();
    assert!(sizes.windows(2).all(|pair| pair[0] == pair[1]), "{sizes:?}");
}

#[test]
fn the_choice_survives_save_and_open_on_cholla() {
    let mut editor = Editor::default();
    editor.open(open_file(CHOLLA).unwrap(), 0).unwrap();
    editor
        .set_ground_material(GroundMaterial::DryDirt, 0)
        .unwrap();
    let text = editor
        .document()
        .to_file_text("cholla", "2026-12-16T00:00:00Z");
    let reopened = open_file(&text).unwrap();
    assert_eq!(reopened.ground_material(), GroundMaterial::DryDirt);
}
