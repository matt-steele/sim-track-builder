//! Golden tests: tracks we know are good must pass with exactly the expected warnings.
//!
//! Our own exports (both oval directions and a closed layout) run everywhere. The
//! Mugello reference is not in the repository (it is 400 MB and not ours to publish):
//! set `STB_MUGELLO_DIR` to the unpacked `mugello/` folder from the project files and
//! run `cargo test --release -p stb-validate -- --ignored`.

use std::path::{Path, PathBuf};

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, build_track_files, prepare_line, write_files};
use stb_core::layout::parse_track_file;
use stb_core::track::{Centreline, CentrelineSource, OvalSpec, Turn};

mod common;
use common::{EXPORT_WARNINGS, TEXTURE_SIDE, assert_warnings, validate};

/// Exports `line` as track `id` under `out` and returns the folder.
fn export(line: &Centreline, id: &str, out: &Path) -> PathBuf {
    let mut spec = ExportSpec::new(id);
    spec.texture_side = TEXTURE_SIDE;
    let (line, spec) = prepare_line(line, &spec, None).unwrap();
    write_files(out, &build_track_files(&line, &spec).unwrap()).unwrap()
}

#[test]
fn ovals_in_both_directions_pass() {
    // Left and right turning ovals differ in every marker heading and gate side.
    let dir = tempfile::tempdir().unwrap();
    for (turn, id) in [(Turn::Left, "oval_left"), (Turn::Right, "oval_right")] {
        let line = OvalSpec {
            turn,
            ..OvalSpec::default()
        }
        .centreline()
        .unwrap();
        assert_warnings(&validate(&export(&line, id, dir.path())), &EXPORT_WARNINGS);
    }
}

#[test]
fn a_closed_layout_passes() {
    // The square circuit fixture goes through the editor's layout path.
    let dir = tempfile::tempdir().unwrap();
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/square-circuit.stbtrack"
    );
    let text = std::fs::read_to_string(fixture).unwrap();
    let line = parse_track_file(&text).unwrap().centreline().unwrap();
    assert_warnings(
        &validate(&export(&line, "square", dir.path())),
        &EXPORT_WARNINGS,
    );
}

/// Mugello, made with Kunos's own tools, passes every check. Its only warning is that it
/// relies on AC's built-in surfaces, which Formula Libre may not define.
#[test]
#[ignore = "needs the Mugello reference track; set STB_MUGELLO_DIR"]
fn mugello_passes() {
    let dir = std::env::var("STB_MUGELLO_DIR").expect("STB_MUGELLO_DIR");
    let report = validate(Path::new(&dir));
    print!("{}", report.to_text());
    assert_warnings(
        &report,
        &["warning: data/surfaces.ini: meshes use AC's built-in GRASS, ROAD, SAND, WALL"],
    );
}

/// A closed stadium: two 300 m straights joined by two left 180° corners.
const STADIUM: &str = r#"{"format": "stb-file", "version": 1, "kind": "track", "name": "stadium",
  "createdAt": "2026-12-15T00:00:00Z", "scenario": {"format": "stb-track", "version": 2,
  "track": {"closed": true, "elements": [
    {"kind": "straight", "widthM": 12, "lengthM": 300, "id": "e0"},
    {"kind": "corner", "widthM": 12, "direction": "left", "tightness": 0.3, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single", "id": "e1"},
    {"kind": "straight", "widthM": 12, "lengthM": 300, "id": "e2"},
    {"kind": "corner", "widthM": 12, "direction": "left", "tightness": 0.3, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single", "id": "e3"}]}}}"#;

#[test]
fn a_layout_with_a_pit_lane_passes_with_its_boxes_on_the_lane() {
    // The editor's default pit lane beside the first straight, exported through the editor.
    let mut editor = Editor::default();
    editor.open(open_file(STADIUM).unwrap(), 0).unwrap();
    editor.add_pit_lane(0, 0).unwrap();
    let mut spec = ExportSpec::new("pit_stadium");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    assert!(folder.join("ai/pit_lane.ai").is_file());
    // With pit_lane.ai written, only the ideal line is still missing.
    assert_warnings(&validate(&folder), &EXPORT_WARNINGS[1..]);
}

#[test]
fn a_wide_crowned_pit_lane_with_long_flares_passes() {
    // A wider pit area, crowned, with long flares at both ends, exported through the editor.
    let mut editor = Editor::default();
    editor.open(open_file(STADIUM).unwrap(), 0).unwrap();
    editor.add_pit_lane(0, 0).unwrap();
    for (path, value) in [
        ("/bodyWidthM", serde_json::json!(14.0)),
        ("/profile", serde_json::json!("crowned")),
        ("/entry/flareM", serde_json::json!(20.0)),
        ("/exit/flareM", serde_json::json!(20.0)),
        ("/entry/widthM", serde_json::json!(8.0)),
        ("/exit/widthM", serde_json::json!(8.0)),
    ] {
        editor.set_pit_setting(path, value, 0).unwrap();
    }
    let mut spec = ExportSpec::new("pit_crowned");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    assert!(folder.join("ai/pit_lane.ai").is_file());
    assert_warnings(&validate(&folder), &EXPORT_WARNINGS[1..]);
}

#[test]
fn a_layout_with_runoff_areas_passes_with_every_area_surface_defined() {
    // The hilly circuit with a gravel trap behind an asphalt runoff, sand and a grass
    // verge, exported through the editor; the file also reopens unchanged.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/runoff-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    assert_eq!(doc.runoff_areas().len(), 4);
    let reopened = open_file(&doc.to_file_text("", "2026-12-15T00:00:00Z")).unwrap();
    assert_eq!(reopened.runoff_areas(), doc.runoff_areas());
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let mut spec = ExportSpec::new("runoff_circuit");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    let ini = std::fs::read_to_string(folder.join("data/surfaces.ini")).unwrap();
    for key in ["RUNOFF", "GRAVEL", "SAND", "GRASS"] {
        assert!(ini.contains(&format!("KEY={key}\r\n")), "{key}");
    }
    assert_warnings(&validate(&folder), &EXPORT_WARNINGS);
}

#[test]
fn a_layout_with_land_terrain_passes_with_hills_that_meet_the_road() {
    // The runoff circuit with an infield hill, an outside hill and a dip: the file reopens
    // with the same points, and the export's land meets the road and runoff with no gaps.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/terrain-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    assert_eq!(doc.terrain_points().len(), 3);
    let reopened = open_file(&doc.to_file_text("", "2026-12-15T00:00:00Z")).unwrap();
    assert_eq!(reopened.terrain_points(), doc.terrain_points());
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let mut spec = ExportSpec::new("terrain_circuit");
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

#[test]
fn a_long_drivable_area_on_a_straight_meets_the_road_with_no_gaps() {
    // T-088: the large circuit with its grass verge stretched to 690 m along a straight.
    // Before the fix, flat slivers along its straight seam left 180 gaps of up to 0.84 m.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/long-verge-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    let verge = doc.runoff_areas().iter().find(|a| a.id == "a4").unwrap();
    assert_eq!(verge.name, "Long grass verge");
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let mut spec = ExportSpec::new("long_verge_circuit");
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

#[test]
fn a_layout_with_kerbs_passes_with_kerbs_that_meet_the_road() {
    // T-020: the terrain circuit with the default kerbs (an apex and an exit kerb per
    // corner), one a 15 cm ramp, one flat and one 2.5 m wide. The kerb meshes share
    // the road's edges, so nothing opens a gap; the file reopens with the same kerbs.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/kerb-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    assert_eq!(doc.kerbs().len(), 8);
    let reopened = open_file(&doc.to_file_text("", "2026-12-15T00:00:00Z")).unwrap();
    assert_eq!(reopened.kerbs(), doc.kerbs());
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let mut spec = ExportSpec::new("kerb_circuit");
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
fn walls_of_every_kind_export_and_validate() {
    // T-022: the terrain circuit with a tyre wall, concrete, Armco over the start line
    // and a catch fence. Walls are not ground, so ground-gaps and spawn heights ignore them.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/walls-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    assert_eq!(doc.walls().len(), 4);
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let mut spec = ExportSpec::new("walls_circuit");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    let text = validate(&folder).to_text();
    for check in ["ground-gaps", "spawn-height", "kn5", "vertex-limit"] {
        assert!(text.contains(&format!("[PASS] {check}")), "{text}");
    }
    // The only new warning is AC's built-in WALL surface having no section.
    assert!(text.contains("built-in WALL"), "{text}");
    assert!(!text.contains("error:"), "{text}");
}

#[test]
fn a_designed_grid_and_pit_boxes_export_and_validate() {
    // T-023: the terrain circuit with nine slots three abreast, pole on the right, and
    // six boxes left of the road: every spawn stands on the hilly land, none buried.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/grid-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    assert_eq!((doc.grid().slots, doc.grid().shape.columns), (9, 3));
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let mut spec = ExportSpec::new("grid_circuit");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    assert_eq!((built.markers.grid_slots, built.markers.pit_boxes), (9, 6));
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    let text = validate(&folder).to_text();
    for check in ["spawn-height", "markers", "ground-gaps"] {
        assert!(text.contains(&format!("[PASS] {check}")), "{text}");
    }
    assert!(!text.contains("error:"), "{text}");
}

#[test]
fn pit_boxes_beside_the_grid_export_and_validate() {
    // T-074: a dozen slots with six boxes starting 40 m behind the start line: the boxes
    // stand beside the grid on the hilly land, none buried, and the markers check passes.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/beside-grid-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    assert!(doc.grid().shape.pit_first_m < 0.0);
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let mut spec = ExportSpec::new("beside_grid_circuit");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    assert_eq!((built.markers.grid_slots, built.markers.pit_boxes), (12, 6));
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    let text = validate(&folder).to_text();
    for check in ["spawn-height", "markers", "ground-gaps"] {
        assert!(text.contains(&format!("[PASS] {check}")), "{text}");
    }
    assert!(!text.contains("error:"), "{text}");
}
