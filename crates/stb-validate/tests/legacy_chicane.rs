//! U-37: a circuit saved before chicanes were removed still opens and exports clean.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, write_files};

#[allow(
    dead_code,
    reason = "shared by several test files, each uses part of it"
)]
mod common;
use common::{TEXTURE_SIDE, assert_warnings, validate};

/// The warnings this circuit has: its walls use AC's built-in surface, and the ideal line is not written yet.
const WARNINGS: [&str; 2] = [
    "warning: data/surfaces.ini: meshes use AC's built-in WALL",
    "warning: data/ideal_line.ai: missing",
];

#[test]
fn a_file_saved_with_a_chicane_opens_as_corners_and_exports_clean() {
    // U-37: the review circuit as saved before chicanes were removed. Its chicane (e12) is
    // now a left and a right corner, and everything anchored to the track (kerbs, walls,
    // elevation points, profile slices, drivable areas, sector lines, the pit lane) is
    // still there, so the export passes like any other.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/legacy-chicane-circuit.stbtrack"
    );
    let text = std::fs::read_to_string(fixture).unwrap();
    assert!(
        text.contains("\"chicane\""),
        "the fixture must hold a chicane"
    );
    let doc = open_file(&text).unwrap();
    assert_eq!(
        doc.track().elements.len(),
        16,
        "one chicane became two corners"
    );
    assert_eq!(doc.kerbs().len(), 17);
    assert_eq!(doc.walls().len(), 2);
    assert_eq!(doc.elevation_points().len(), 4);
    assert_eq!(doc.runoff_areas().len(), 2);
    assert_eq!(doc.sector_lines().map_or(0, <[_]>::len), 2);
    assert!(doc.pit_lane().is_some());
    let saved = doc.to_file_text("", "2026-12-15T00:00:00Z");
    assert!(
        !saved.contains("\"kind\":\"chicane\""),
        "saving writes no chicane"
    );
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let mut spec = ExportSpec::new("legacy_chicane");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    let report = validate(&folder);
    assert_warnings(&report, &WARNINGS);
    let text = report.to_text();
    for check in ["ground-gaps", "spawn-height", "ai-lines", "road-shape"] {
        assert!(text.contains(&format!("[PASS] {check}")), "{text}");
    }
}
