//! Unit tests for building a track folder from the editor.

use super::*;
use crate::editor::open_file;
use crate::export::ExportSpec;

/// A closed stadium circuit: two 300 m straights joined by two left 180° corners.
const STADIUM: &str = r#"{"format": "stb-file", "version": 1, "kind": "track", "name": "stadium",
  "createdAt": "2026-12-15T00:00:00Z", "scenario": {"format": "stb-track", "version": 2,
  "track": {"closed": true, "elements": [
    {"kind": "straight", "widthM": 10, "lengthM": 300, "id": "e0"},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single", "id": "e1"},
    {"kind": "straight", "widthM": 10, "lengthM": 300, "id": "e2"},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single", "id": "e3"}]}}}"#;

/// An editor holding the stadium circuit.
fn stadium_editor() -> Editor {
    let mut editor = Editor::default();
    editor.open(open_file(STADIUM).unwrap(), 0).unwrap();
    editor
}

#[test]
fn builds_a_checked_folder_with_the_ai_on_the_racing_line() {
    let editor = stadium_editor();
    let built = editor.build_export(&ExportSpec::new("stb_test")).unwrap();
    assert!(built.length_m > 0.0);
    assert!(built.files.get("ai/fast_lane.ai").is_some());
    // The racing line swings across the road, so the AI line is not the centreline.
    let road = editor.layout().centreline().unwrap();
    let ai = ai_centreline(
        editor.layout(),
        editor.racing_line(),
        road.frames()[0].position,
    )
    .unwrap();
    assert!(
        ai.frames()
            .iter()
            .any(|f| (f.half_width_left - f.half_width_right).abs() > 0.1)
    );
}

#[test]
fn reports_a_bad_setting_as_an_export_error() {
    let mut spec = ExportSpec::new("stb_test");
    spec.texture_side = 0;
    assert!(stadium_editor().build_export(&spec).is_err());
}

#[test]
fn reports_an_open_layout_as_a_layout_error() {
    let err = Editor::default()
        .build_export(&ExportSpec::new("stb_test"))
        .unwrap_err();
    assert!(matches!(err, ExportError::Layout(_)));
}

#[test]
fn a_full_grid_needs_no_note() {
    let spec = ExportSpec::new("stb_test");
    let built = stadium_editor().build_export(&spec).unwrap();
    assert_eq!(built.markers.grid_slots, spec.scene.grid_slots);
    assert_eq!(built.marker_note(&spec), None);
}

#[test]
fn a_cut_down_grid_is_noted_with_the_length_the_full_one_needs() {
    // The stadium with 60 m straights holds fewer than the default dozen.
    let short = STADIUM.replace("\"lengthM\": 300", "\"lengthM\": 60");
    let mut editor = Editor::default();
    editor.open(open_file(&short).unwrap(), 0).unwrap();
    let spec = ExportSpec::new("stb_test");
    let built = editor.build_export(&spec).unwrap();
    assert!(built.markers.grid_slots < spec.scene.grid_slots);
    let note = built.marker_note(&spec).expect("noted");
    assert!(note.contains("168 m"), "{note}");
    assert!(note.contains(&format!("fits {} grid slots", built.markers.grid_slots)));
    // The folder's track info lists the boxes actually placed.
    let ui: serde_json::Value =
        serde_json::from_slice(built.files.get("ui/ui_track.json").unwrap()).unwrap();
    assert_eq!(ui["pitboxes"], built.markers.pit_boxes.to_string());
}

#[test]
fn a_chosen_start_straight_holds_the_grid_or_says_it_is_too_short() {
    // The stadium's second straight (element 2) is long enough for the full grid.
    let mut editor = stadium_editor();
    editor.set_start_element(Some(2), 0).unwrap();
    let spec = ExportSpec::new("stb_test");
    let built = editor.build_export(&spec).unwrap();
    assert_eq!(built.marker_note(&spec), None);
    // Shortened to 30 m, it cannot hold even one slot and box, and the error says so.
    editor
        .set_field(2, "lengthM", serde_json::json!(30.0), 10_000)
        .unwrap();
    editor
        .set_field(0, "lengthM", serde_json::json!(30.0), 20_000)
        .unwrap();
    let error = editor.build_export(&spec).unwrap_err().to_string();
    assert!(error.contains("start/finish straight"), "{error}");
}
