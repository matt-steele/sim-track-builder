//! Golden test for imported real ground (T-058): the terrain circuit placed at 45 N,
//! 7 E with true north turned 12 degrees, over about 40 m of ridges and a bowl imported
//! with the editor's importer from a synthetic latitude and longitude GeoTIFF, so no
//! third-party data is in the repository. The imported ground must
//! survive a save, and the land it shapes must meet the road and the areas with no gaps.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, write_files};

#[allow(
    dead_code,
    reason = "shared by several test files, each uses part of it"
)]
mod common;
use common::{EXPORT_WARNINGS, TEXTURE_SIDE, assert_warnings, validate};

#[test]
fn a_layout_on_imported_ground_passes_with_land_that_meets_the_road() {
    // The file reopens with the same ground, and the land meets the road with no gaps.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/ground-import-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    let ground = doc
        .imported_ground()
        .expect("the fixture has imported ground");
    assert_eq!(ground.source, "synthetic-hills.tif");
    let (low, high) = ground.height_range();
    assert!(high - low > 20.0, "the ground should have real relief");
    let reopened = open_file(&doc.to_file_text("", "2026-12-16T00:00:00Z")).unwrap();
    assert_eq!(reopened.imported_ground(), doc.imported_ground());
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let mut spec = ExportSpec::new("ground_import_circuit");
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
