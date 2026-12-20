//! Golden test for reversing a track with a pit lane (slice I, B-06): both directions
//! export and validate, and the pit boxes stand in the same places in the other order.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, write_files};
use stb_core::kn5::{Kn5, NodeKind, read_kn5};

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
/// How close the same pit box must be in both directions, metres.
const SAME_BOX_M: f64 = 0.05;
/// Pit boxes the lane is set to hold.
const BOXES: usize = 6;

/// The plan positions of `AC_PIT_0`, `AC_PIT_1`, ... in a track's kn5.
fn pit_boxes(kn5: &Kn5) -> Vec<(f64, f64)> {
    (0..)
        .map_while(|i| {
            let name = format!("AC_PIT_{i}");
            kn5.root.children.iter().find(|n| n.name == name)
        })
        .map(|node| {
            let NodeKind::Dummy { matrix } = node.kind else {
                panic!("{} is not a dummy", node.name)
            };
            (f64::from(matrix[12]), f64::from(matrix[14]))
        })
        .collect()
}

/// Exports `editor` as `name`, checks it validates, and returns its pit boxes.
fn export_and_check(editor: &Editor, name: &str) -> Vec<(f64, f64)> {
    let mut spec = ExportSpec::new(name);
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    assert!(folder.join("ai/pit_lane.ai").is_file());
    assert_warnings(&validate(&folder), &PIT_EXPORT_WARNINGS);
    let kn5 = read_kn5(&std::fs::read(folder.join(format!("{name}.kn5"))).unwrap()).unwrap();
    pit_boxes(&kn5)
}

#[test]
fn a_reversed_pit_lane_exports_and_validates_with_its_boxes_in_the_same_places() {
    let mut editor = Editor::default();
    editor.open(open_file(STADIUM).unwrap(), 0).unwrap();
    editor.add_pit_lane(0, 0).unwrap();
    for (path, value) in [
        ("/boxes/count", serde_json::json!(BOXES)),
        ("/entry/leaveDeg", serde_json::json!(12.0)),
        ("/exit/areaOffsetM", serde_json::json!(1.5)),
    ] {
        editor.set_pit_setting(path, value, 0).unwrap();
    }
    let forward = export_and_check(&editor, "pit_forward");
    editor.reverse_direction(1).unwrap();
    let back = export_and_check(&editor, "pit_reversed");
    assert_eq!(forward.len(), BOXES);
    assert_eq!(back.len(), BOXES);
    // The last box driving one way is the first driving the other.
    for (a, b) in forward.iter().zip(back.iter().rev()) {
        let gap = (a.0 - b.0).hypot(a.1 - b.1);
        assert!(gap < SAME_BOX_M, "{gap} m apart");
    }
}

/// The distance between two plan positions.
fn apart(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

#[test]
fn a_two_column_lane_exports_and_validates_with_boxes_numbered_by_row() {
    let mut editor = Editor::default();
    editor.open(open_file(STADIUM).unwrap(), 0).unwrap();
    editor.add_pit_lane(0, 0).unwrap();
    for (path, value) in [
        ("/boxes/count", serde_json::json!(BOXES)),
        ("/boxes/columns", serde_json::json!(2)),
        ("/boxes/side", serde_json::json!("right")),
    ] {
        editor.set_pit_setting(path, value, 0).unwrap();
    }
    let boxes = export_and_check(&editor, "pit_two_columns");
    assert_eq!(boxes.len(), BOXES);
    // P1 and P2 share a row (across the lane from each other), P3 and P4 the next row back.
    let across = apart(boxes[0], boxes[1]);
    assert!(across > 1.0 && across < 12.0, "{across} m across");
    let row_spacing = apart(boxes[0], boxes[2]);
    assert!((apart(boxes[1], boxes[3]) - row_spacing).abs() < SAME_BOX_M);
    assert!(row_spacing > across);
}
