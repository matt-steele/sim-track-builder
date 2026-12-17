//! Golden test for pit lane geometry (flares, area width, cross-section) and for
//! "Add pit lane" on a real track (T-154, T-155). Kept apart from `golden.rs`, which
//! is at the file-size limit.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, write_files};
use stb_core::layout::station_s;
use stb_core::pit::{PitWarning, Side};
use stb_validate::Severity;

#[allow(
    dead_code,
    reason = "shared by several test files, each uses part of it"
)]
mod common;
use common::{PIT_EXPORT_WARNINGS, TEXTURE_SIDE, assert_warnings, validate};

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
    assert_warnings(&validate(&folder), &PIT_EXPORT_WARNINGS);
}

#[test]
fn narrow_entry_and_exit_roads_tapering_into_a_wide_pit_area_pass() {
    // Static 7 m roads that leave at an angle and widen into a 14 m pit area over 25 m.
    let mut editor = Editor::default();
    editor.open(open_file(STADIUM).unwrap(), 0).unwrap();
    editor.add_pit_lane(0, 0).unwrap();
    for (path, value) in [
        ("/bodyWidthM", serde_json::json!(14.0)),
        ("/entry/widthM", serde_json::json!(7.0)),
        ("/exit/widthM", serde_json::json!(7.0)),
        ("/entry/areaTaperM", serde_json::json!(25.0)),
        ("/exit/areaTaperM", serde_json::json!(25.0)),
        ("/entry/leaveDeg", serde_json::json!(12.0)),
        ("/exit/leaveDeg", serde_json::json!(12.0)),
    ] {
        editor.set_pit_setting(path, value, 0).unwrap();
    }
    let mut spec = ExportSpec::new("pit_static_roads");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    assert!(folder.join("ai/pit_lane.ai").is_file());
    assert_warnings(&validate(&folder), &PIT_EXPORT_WARNINGS);
}

#[test]
fn entry_and_exit_roads_lined_up_with_opposite_sides_of_the_pit_area_pass() {
    // 7 m roads into a 14 m area: the entry lines up with its right edge, the exit with its left.
    let mut editor = Editor::default();
    editor.open(open_file(STADIUM).unwrap(), 0).unwrap();
    editor.add_pit_lane(0, 0).unwrap();
    for (path, value) in [
        ("/bodyWidthM", serde_json::json!(14.0)),
        ("/entry/widthM", serde_json::json!(7.0)),
        ("/exit/widthM", serde_json::json!(7.0)),
        ("/entry/areaOffsetM", serde_json::json!(-3.5)),
        ("/exit/areaOffsetM", serde_json::json!(3.5)),
    ] {
        editor.set_pit_setting(path, value, 0).unwrap();
    }
    let mut spec = ExportSpec::new("pit_offset_roads");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    assert!(folder.join("ai/pit_lane.ai").is_file());
    assert_warnings(&validate(&folder), &PIT_EXPORT_WARNINGS);
}

#[test]
fn a_painted_pit_lane_with_custom_markings_passes_and_unpainted_does_too() {
    // Wider lane lines, a deep hot lane and big box outlines; then every marking off.
    for (name, settings) in [
        (
            "pit_paint",
            vec![
                ("/markings/lineWidthM", serde_json::json!(0.25)),
                ("/markings/hotLaneM", serde_json::json!(6.0)),
                ("/markings/secondaryLaneM", serde_json::json!(2.0)),
                ("/markings/boxLengthM", serde_json::json!(8.0)),
                ("/markings/boxWidthM", serde_json::json!(4.0)),
            ],
        ),
        (
            "pit_no_paint",
            vec![("/markings/lineWidthM", serde_json::json!(0.0))],
        ),
    ] {
        let mut editor = Editor::default();
        editor.open(open_file(STADIUM).unwrap(), 0).unwrap();
        editor.add_pit_lane(0, 0).unwrap();
        for (path, value) in settings {
            editor.set_pit_setting(path, value, 0).unwrap();
        }
        let mut spec = ExportSpec::new(name);
        spec.texture_side = TEXTURE_SIDE;
        let built = editor.build_export(&spec).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let folder = write_files(dir.path(), &built.files).unwrap();
        assert_warnings(&validate(&folder), &PIT_EXPORT_WARNINGS);
    }
}

/// The usability run's Laguna Seca, which carries a pit lane of its own.
const LAGUNA: &str = include_str!("fixtures/laguna-seca-circuit.stbtrack");
/// How much of Laguna's straight lies before its start line (the 254 m straight and a kink), metres.
const STRAIGHT_BEFORE_LINE_M: f64 = 270.0;

#[test]
fn adding_a_pit_lane_on_laguna_fits_its_boxes_on_its_side_and_exports_clean() {
    // Take the saved pit lane off and add a fresh one on the front straight (element 0).
    let mut editor = Editor::default();
    editor.open(open_file(LAGUNA).unwrap(), 0).unwrap();
    editor.remove_pit_lane(0).unwrap();
    editor.add_pit_lane(0, 0).unwrap();
    let pit = editor.document().pit_lane().unwrap().clone();
    // Every place is on the lane's side, the inside of an anticlockwise circuit.
    for point in [&pit.entry.at, &pit.anchor.at, &pit.exit.at] {
        assert_eq!(point.side, Side::Left);
    }
    // The entry sits before the lap start, within the straight's run back from the line.
    let ids = editor.document().ids();
    let entry_s = station_s(&pit.entry.at.station, ids, editor.layout()).unwrap();
    let back = editor.layout().length_m - entry_s;
    assert!(
        back > 0.0 && back < STRAIGHT_BEFORE_LINE_M,
        "entry {back} m before the line"
    );
    // Every box fits, and the lane builds with no warnings (no crossing, no tight bend).
    let shape = editor.pit_shape().unwrap().unwrap();
    assert_eq!(shape.boxes.len(), pit.boxes.count);
    assert!(shape.warnings.is_empty(), "{:?}", shape.warnings);
    // The export has no errors, ground gaps included.
    let mut spec = ExportSpec::new("laguna_new_pit");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    let report = validate(&folder);
    assert_eq!(report.count(Severity::Error), 0, "{}", report.to_text());
}

/// A stadium whose pit exit crosses over its start straight on a bridge (T-086).
const PIT_CROSSING: &str = include_str!("fixtures/pit-crossing-circuit.stbtrack");

#[test]
fn a_pit_exit_crossing_the_track_stands_its_clearance_over_it_and_exports_clean() {
    let mut editor = Editor::default();
    editor.open(open_file(PIT_CROSSING).unwrap(), 0).unwrap();
    // One crossing, with room for its ramps: the only warning is that it is shallow (T-214).
    let shape = editor.pit_shape().unwrap().unwrap();
    assert_eq!(shape.crossings.len(), 1);
    assert!(
        matches!(shape.warnings[..], [PitWarning::ShallowCrossing { .. }]),
        "{:?}",
        shape.warnings
    );
    // Over the road (level, at 0 m) the lane stands at least its clearance.
    let pit = editor.document().pit_lane().unwrap().clone();
    let scene = editor.pit_scene().unwrap();
    let crossing = shape.crossings[0];
    let lowest = scene.lane.frames()[crossing.first..=crossing.last]
        .iter()
        .map(|f| f.position.y)
        .fold(f64::INFINITY, f64::min);
    assert!(lowest >= pit.exit.clearance_m, "{lowest}");
    // The export has only the usual warnings: no ground gaps under or beside the bridge.
    let mut spec = ExportSpec::new("pit_crossing");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    assert_warnings(&validate(&folder), &PIT_EXPORT_WARNINGS);
}
