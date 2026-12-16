//! Golden tests for fixtures added after `golden.rs` reached its size limit: each
//! opens a saved track, exports it and must pass `stb-validate`.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, write_files};

#[allow(
    dead_code,
    reason = "shared by several test files, each uses part of it"
)]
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
    // The surfaces check runs before the AI line's, so the wall warning comes first.
    let mut expected = vec![
        EXPORT_WARNINGS[0],
        "warning: ai/fast_lane.ai: the road climbs or drops",
    ];
    expected.extend(&EXPORT_WARNINGS[1..]);
    assert_warnings(&report, &expected);
}

/// The plan position `(x, z)` of the dummy named `name` in a track's kn5.
fn dummy_at(kn5: &stb_core::kn5::Kn5, name: &str) -> (f64, f64) {
    let node = kn5.root.children.iter().find(|n| n.name == name).unwrap();
    let stb_core::kn5::NodeKind::Dummy { matrix } = node.kind else {
        panic!("{name} is not a dummy")
    };
    (f64::from(matrix[12]), f64::from(matrix[14]))
}

#[test]
fn a_separate_timing_line_exports_apart_from_the_start_and_validates() {
    // T-140: a square circuit that starts on its first straight and times laps on the
    // third (as at Circuit of the Americas), with a sector line counted from that line.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/timing-line-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    assert!(doc.timing_line().is_some());
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let mut spec = ExportSpec::new("timing_line_circuit");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    let report = validate(&folder);
    assert_warnings(&report, &EXPORT_WARNINGS);
    // Gate 0 is on the timing line, away from the grid's start; gate 1 follows it.
    let kn5 =
        stb_core::kn5::read_kn5(&std::fs::read(folder.join("timing_line_circuit.kn5")).unwrap())
            .unwrap();
    let apart = |a: &str, b: &str| {
        let ((ax, az), (bx, bz)) = (dummy_at(&kn5, a), dummy_at(&kn5, b));
        (ax - bx).hypot(az - bz)
    };
    assert!(apart("AC_START_0", "AC_TIME_0_L") > 200.0);
    assert!(apart("AC_TIME_0_L", "AC_TIME_1_L") > 100.0);
}
