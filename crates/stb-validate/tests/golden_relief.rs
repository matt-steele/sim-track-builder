//! Golden test for generated relief (T-042): the terrain circuit with 30 m of rolling
//! relief over its hills. The relief must survive a save, and the land it shapes must
//! meet the road and the areas with no gaps.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, write_files};

#[allow(
    dead_code,
    reason = "shared by several test files, each uses part of it"
)]
mod common;
use common::{EXPORT_WARNINGS, TEXTURE_SIDE, assert_warnings, validate};

#[test]
fn a_layout_with_relief_passes_with_hills_that_meet_the_road() {
    // The file reopens with the same relief, and the land meets the road with no gaps.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/relief-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    let relief = doc.relief().expect("the fixture has relief");
    assert!((relief.height_m - 30.0).abs() < f64::EPSILON);
    let reopened = open_file(&doc.to_file_text("", "2026-12-16T00:00:00Z")).unwrap();
    assert_eq!(reopened.relief(), doc.relief());
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let mut spec = ExportSpec::new("relief_circuit");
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
