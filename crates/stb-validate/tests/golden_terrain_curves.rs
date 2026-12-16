//! Golden test for terrain curves: the terrain circuit with a ridge crossing its first
//! straight into the infield hill and a valley outside its last straight. The curves
//! must survive a save, and the land they shape must meet the road with no gaps.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, write_files};

#[allow(
    dead_code,
    reason = "shared by several test files, each uses part of it"
)]
mod common;
use common::{EXPORT_WARNINGS, TEXTURE_SIDE, assert_warnings, validate};

#[test]
fn a_layout_with_terrain_curves_passes_with_ridges_that_meet_the_road() {
    // The terrain circuit with a ridge crossing its first straight and a valley outside:
    // the file reopens with the same curves, and the land meets the road with no gaps.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/terrain-curve-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    assert_eq!(doc.terrain_curves().len(), 2);
    let reopened = open_file(&doc.to_file_text("", "2026-12-16T00:00:00Z")).unwrap();
    assert_eq!(reopened.terrain_curves(), doc.terrain_curves());
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let mut spec = ExportSpec::new("terrain_curve_circuit");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    let report = validate(&folder);
    assert!(
        report.to_text().contains("[PASS] ground-gaps"),
        "{}",
        report.to_text()
    );
    assert_warnings(&report, &EXPORT_WARNINGS);
}
