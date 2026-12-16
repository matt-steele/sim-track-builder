//! Golden tests for default drivable areas that overlap on a hairpin (T-194): the
//! Aurelia showcase tracks left `ground-gaps` errors where a gravel trap's outer edge
//! ran a few centimetres from the asphalt run-off's, at heights a decimetre apart.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, write_files};

#[allow(
    dead_code,
    reason = "shared by several test files, each uses part of it"
)]
mod common;
use common::{TEXTURE_SIDE, validate};

/// Exports the saved track `fixture` and returns the validator's report text.
fn export_and_validate(fixture: &str, id: &str) -> String {
    let path = format!("{}/tests/fixtures/{fixture}", env!("CARGO_MANIFEST_DIR"));
    let doc = open_file(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let mut spec = ExportSpec::new(id);
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    validate(&folder).to_text()
}

#[test]
fn the_cape_circuit_with_default_areas_has_no_ground_gaps() {
    // Two gaps of up to 6 cm at the first hairpin before the fix.
    let text = export_and_validate("aurelia-cape-circuit.stbtrack", "aurelia_cape");
    assert!(text.contains("[PASS] ground-gaps"), "{text}");
}

#[test]
fn the_hillclimb_with_default_areas_has_no_ground_gaps() {
    // Fifteen gaps of up to 19 cm on the climb before the fix.
    let text = export_and_validate("aurelia-hillclimb.stbtrack", "aurelia_hillclimb");
    assert!(text.contains("[PASS] ground-gaps"), "{text}");
}
