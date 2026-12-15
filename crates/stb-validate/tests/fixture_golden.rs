//! Golden tests for fixtures added after `golden.rs` reached its size limit: each
//! opens a saved track, exports it and must pass `stb-validate`.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, write_files};

mod common;
use common::{EXPORT_WARNINGS, TEXTURE_SIDE, assert_warnings, validate};

#[test]
fn verge_bands_export_and_validate() {
    // T-021: the hilly circuit with bands added by the editor's band tool: grass
    // verges either side of a straight, a gravel band round the outside of a corner
    // and an asphalt band through the start line. Each is an area of one even width,
    // so they export like any area and must meet the road and land with no gaps.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/band-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    let areas = doc.runoff_areas();
    assert_eq!(areas.len(), 4);
    for area in areas {
        let first = area.points[0].offset_m;
        assert!(
            area.points
                .iter()
                .all(|p| (p.offset_m - first).abs() < 1e-9),
            "{}",
            area.name
        );
    }
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let mut spec = ExportSpec::new("band_circuit");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    let report = validate(&folder);
    let text = report.to_text();
    assert!(text.contains("[PASS] ground-gaps"), "{text}");
    assert_warnings(&report, &EXPORT_WARNINGS);
}

#[test]
fn a_steep_circuit_exports_with_its_ground_meeting_the_road() {
    // T-110: a circuit climbing 40 m over short straights (grades near 40%). The ground
    // must still meet the road with no gaps; the only new finding is the grade warning.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/steep-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    assert_eq!(doc.elevation_points().len(), 3);
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let mut spec = ExportSpec::new("steep_circuit");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    let report = validate(&folder);
    let text = report.to_text();
    assert!(text.contains("[PASS] ground-gaps"), "{text}");
    let mut expected = vec!["warning: ai/fast_lane.ai: the road climbs or drops"];
    expected.extend(EXPORT_WARNINGS);
    assert_warnings(&report, &expected);
}
