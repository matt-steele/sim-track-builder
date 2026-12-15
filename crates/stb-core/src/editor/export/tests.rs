//! Unit tests for building a track folder from the editor.

use super::*;
use crate::acdata::read_fast_lane;
use crate::editor::Edge;
use crate::editor::open_file;
use crate::export::ExportSpec;
use crate::kn5::{NodeKind, read_kn5};
use crate::layout::{Station, station_s};
use crate::line::ai_centreline;
use crate::scene::SPAWN_CLEARANCE_M;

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
pub(super) fn stadium_editor() -> Editor {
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
    assert_eq!(built.marker_note(), None);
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
    let note = built.marker_note().expect("noted");
    assert!(note.contains("172 m"), "{note}");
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
    assert_eq!(built.marker_note(), None);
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

/// Highest and lowest Y of every road and grass vertex in a built track's `.kn5`.
fn ground_heights(built: &BuiltTrack) -> (f32, f32) {
    let kn5 = read_kn5(built.files.get("stb_test.kn5").unwrap()).unwrap();
    let mut range = (f32::MAX, f32::MIN);
    for node in kn5.root.walk() {
        if let NodeKind::Mesh(mesh) = &node.kind
            && !node.name.starts_with("AC_")
        {
            for v in &mesh.vertices {
                range = (range.0.min(v.position[1]), range.1.max(v.position[1]));
            }
        }
    }
    range
}

/// How far the dummy called `name` sits above the collision ground under it, in a
/// built track's `.kn5`, metres.
fn height_above_ground(built: &BuiltTrack, name: &str) -> f64 {
    let kn5 = read_kn5(built.files.get("stb_test.kn5").unwrap()).unwrap();
    let at = kn5
        .root
        .walk()
        .iter()
        .find_map(|n| match (&n.kind, n.name == name) {
            (NodeKind::Dummy { matrix }, true) => Some(crate::math::Vec3::new(
                f64::from(matrix[12]),
                f64::from(matrix[13]),
                f64::from(matrix[14]),
            )),
            _ => None,
        })
        .unwrap();
    let ground = crate::kn5::probe::SurfaceProbe::ground_from_kn5s([&kn5]);
    at.y - ground.nearest_height(at).unwrap()
}

#[test]
fn a_hilly_track_exports_with_road_ai_and_grid_on_the_heights() {
    // A 12 m hill at the far straight's middle, the start straight held at 0 m.
    let mut editor = stadium_editor();
    editor
        .add_elevation_point(Station::new("e0", 0.5), 0.0, 0)
        .unwrap();
    let top = editor
        .add_elevation_point(Station::new("e2", 0.5), 12.0, 0)
        .unwrap();
    editor.set_elevation_linked(&top, false, 0).unwrap();
    editor
        .set_elevation_height(&top, Edge::Left, 13.0, 0)
        .unwrap();
    let built = editor.build_export(&ExportSpec::new("stb_test")).unwrap();
    // The ground reaches the hill top (13 m at the raised edge) and never goes below 0.
    let (low, high) = ground_heights(&built);
    assert!(low > -0.01 && (high - 13.0).abs() < 0.05, "{low} {high}");
    // The AI line climbs too, and the pole slot and first pit box stand the spawn
    // clearance above the ground under them (T-070).
    let ai = read_fast_lane(built.files.get("ai/fast_lane.ai").unwrap()).unwrap();
    let peak = ai.iter().map(|p| p.position.y).fold(f64::MIN, f64::max);
    assert!(peak > 11.0, "{peak}");
    assert!(ai.iter().any(|p| p.forward.y > 0.01));
    for spawn in ["AC_START_0", "AC_PIT_0", "AC_HOTLAP_START_0"] {
        let clearance = height_above_ground(&built, spawn);
        assert!(
            (clearance - SPAWN_CLEARANCE_M).abs() < 1e-3,
            "{spawn} {clearance}"
        );
    }
    // A level track has no heights at all.
    let flat = stadium_editor()
        .build_export(&ExportSpec::new("stb_test"))
        .unwrap();
    assert_eq!(ground_heights(&flat), (0.0, 0.0));
}

#[test]
fn a_pit_lane_exports_its_road_boxes_and_ai_line() {
    let mut editor = stadium_editor();
    editor.add_pit_lane(0, 0).unwrap();
    let shape = editor.pit_shape().unwrap().unwrap();
    let spec = ExportSpec::new("stb_test");
    let built = editor.build_export(&spec).unwrap();
    assert!(built.has_pit_lane);
    assert_eq!(built.markers.pit_boxes, shape.boxes.len());
    assert_eq!(built.marker_note(), None);
    // The pit lane's AI line reads back, starting and ending on the racing line.
    let pit = read_fast_lane(built.files.get("ai/pit_lane.ai").unwrap()).unwrap();
    assert!(pit.len() > 100);
    // The model has PIT road meshes and one AC_PIT box per box on the lane.
    let kn5 = read_kn5(built.files.get("stb_test.kn5").unwrap()).unwrap();
    let names: Vec<&str> = kn5.root.walk().iter().map(|n| n.name.as_str()).collect();
    assert!(names.iter().any(|n| n.starts_with("01PIT")));
    let pits = names.iter().filter(|n| n.starts_with("AC_PIT_")).count();
    // Each box is a dummy with a same-named cube beneath it.
    assert_eq!(pits, 2 * shape.boxes.len());
    let ui: serde_json::Value =
        serde_json::from_slice(built.files.get("ui/ui_track.json").unwrap()).unwrap();
    assert_eq!(ui["pitboxes"], shape.boxes.len().to_string());
    let surfaces = String::from_utf8_lossy(built.files.get("data/surfaces.ini").unwrap());
    assert!(surfaces.contains("KEY=PIT\r\n"));
}

#[test]
fn a_crossing_pit_lane_is_refused_at_export() {
    let mut editor = stadium_editor();
    editor.add_pit_lane(0, 0).unwrap();
    let side = editor
        .document()
        .pit_lane()
        .unwrap()
        .anchor
        .at
        .side
        .opposite();
    let value = serde_json::to_value(side).unwrap();
    editor
        .set_pit_setting("/exit/at/side", value, 10_000)
        .unwrap();
    let error = editor
        .build_export(&ExportSpec::new("stb_test"))
        .unwrap_err();
    assert!(
        matches!(error, ExportError::Pit(PitExportError::CrossesTrack)),
        "{error}"
    );
}

#[test]
fn the_road_height_holds_off_road_points_to_the_road_edge() {
    // The far straight's left edge raised to 3 m, its right edge at 1 m.
    let mut editor = stadium_editor();
    let point = editor
        .add_elevation_point(Station::new("e2", 0.5), 1.0, 0)
        .unwrap();
    editor.set_elevation_linked(&point, false, 0).unwrap();
    editor
        .set_elevation_height(&point, Edge::Left, 3.0, 0)
        .unwrap();
    let surface = editor.elevation_baseline().unwrap();
    let layout = editor.layout();
    let s = station_s(&Station::new("e2", 0.5), editor.document().ids(), layout).unwrap();
    let sample = layout.track_at(s);
    let (x, y) = (sample.pose.x, sample.pose.y);
    let section = surface.section(s);
    let on_centre = road_height(layout, &surface, x, y);
    assert!(
        (on_centre - section.height_at(0.0, sample.half_width, sample.half_width)).abs() < 1e-6
    );
    // 30 m off either side reads the edge's own height.
    let (sin, cos) = sample.pose.heading.sin_cos();
    let left = road_height(layout, &surface, x - 30.0 * sin, y + 30.0 * cos);
    let right = road_height(layout, &surface, x + 30.0 * sin, y - 30.0 * cos);
    assert!((left - section.left_m).abs() < 1e-6, "{left}");
    assert!((right - section.right_m).abs() < 1e-6, "{right}");
}

#[test]
fn an_export_snapshot_builds_the_same_folder_without_the_history() {
    // Give the editor some undo history and a selection first.
    let mut editor = stadium_editor();
    editor.select(Some(0)).unwrap();
    editor.set_all_widths(12.0, 5_000).unwrap();
    assert!(editor.can_undo());
    let snapshot = editor.export_snapshot();
    // The snapshot carries the document, layout and line, and nothing else.
    assert_eq!(snapshot.document(), editor.document());
    assert_eq!(snapshot.layout(), editor.layout());
    assert!(!snapshot.can_undo());
    assert_eq!(snapshot.selected(), None);
    // Both export byte for byte the same files.
    let spec = ExportSpec::new("stb_test");
    let a = editor.build_export(&spec).unwrap();
    let b = snapshot.build_export(&spec).unwrap();
    assert_eq!(a.files, b.files);
}

#[test]
fn pit_scene_is_the_lane_and_boxes_the_export_builds() {
    // No pit lane, no scene.
    assert!(stadium_editor().pit_scene().is_none());
    // With one, the scene holds the lane's road and every box, as the shape has them.
    let mut editor = stadium_editor();
    editor.add_pit_lane(0, 0).unwrap();
    let shape = editor.pit_shape().unwrap().unwrap();
    let scene = editor.pit_scene().unwrap();
    assert_eq!(scene.lane.len(), shape.samples.len());
    assert_eq!(scene.boxes.len(), shape.boxes.len());
}
