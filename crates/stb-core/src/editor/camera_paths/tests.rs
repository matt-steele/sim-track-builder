//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::pit::test_support::{ids, stadium_spec};
use serde_json::json;

/// A first straight long enough for a new lane's default boxes and blends, metres.
const ROOMY_STRAIGHT_M: f64 = 400.0;

/// An editor with a pit lane beside a long first straight.
fn with_pit() -> Editor {
    let mut editor = Editor::default();
    editor
        .set_field(0, "lengthM", json!(ROOMY_STRAIGHT_M), 0)
        .unwrap();
    editor.add_pit_lane(0, 0).unwrap();
    editor
}

/// A closed circuit (the pit tests' stadium) with a pit lane beside its first straight.
fn circuit_with_pit() -> Editor {
    let mut editor = Editor::default();
    editor
        .open(
            Document::from_track(stadium_spec(), ids(), FileMeta::default()),
            0,
        )
        .unwrap();
    editor
        .set_field(0, "lengthM", json!(ROOMY_STRAIGHT_M), 0)
        .unwrap();
    editor.add_pit_lane(0, 0).unwrap();
    editor
}

#[test]
fn without_a_pit_lane_only_the_racing_line_is_offered() {
    let editor = Editor::default();
    assert_eq!(editor.camera_path_kinds(), vec![PathKind::RacingLine]);
    assert!(editor.camera_path(PathKind::PitLane).is_none());
    assert!(editor.camera_path(PathKind::PitRun).is_none());
    assert!(editor.camera_path(PathKind::RacingLine).is_some());
}

#[test]
fn a_pit_lane_adds_the_lane_and_the_run() {
    let editor = with_pit();
    assert_eq!(editor.camera_path_kinds(), PathKind::ALL.to_vec());
}

#[test]
fn the_lane_path_marks_entry_boxes_limit_and_exit() {
    let editor = with_pit();
    let path = editor.pit_lane_path().unwrap();
    let kinds = |k: MarkerKind| path.markers().iter().filter(|m| m.kind == k).count();
    assert_eq!(kinds(MarkerKind::PitEntry), 1);
    assert_eq!(kinds(MarkerKind::PitExit), 1);
    assert_eq!(kinds(MarkerKind::SpeedLimit), 2);
    assert!(kinds(MarkerKind::PitBox) >= 1);
    // Boxes are numbered from 1, P1 is the one nearest the exit, and the last marker is the exit.
    let boxes: Vec<_> = path
        .markers()
        .iter()
        .filter(|m| m.kind == MarkerKind::PitBox)
        .collect();
    let nearest_exit = boxes.iter().max_by(|a, b| a.s.total_cmp(&b.s)).unwrap();
    assert_eq!(nearest_exit.label, "1");
    assert!(path.markers().iter().all(|m| m.s <= path.length_m()));
    assert_eq!(path.markers().last().unwrap().kind, MarkerKind::PitExit);
}

#[test]
fn the_lane_path_is_the_lanes_length_and_follows_the_road() {
    let editor = with_pit();
    let scene = editor.pit_scene().unwrap();
    let path = editor.pit_lane_path().unwrap();
    let last = scene.lane.frames().last().unwrap().distance;
    assert!((path.length_m() - last).abs() < 1e-9);
    // Walking the lane never jumps the eye.
    let mut previous = path.pose(0.0, 1.0).eye;
    let mut s = 1.0;
    while s < path.length_m() {
        let eye = path.pose(s, 1.0).eye;
        assert!((eye - previous).length() < 2.0, "jump at {s}");
        previous = eye;
        s += 1.0;
    }
}

#[test]
fn the_run_leads_in_and_out_around_the_lane() {
    let editor = circuit_with_pit();
    let lane = editor.pit_lane_path().unwrap();
    let run = editor.pit_run_path().unwrap();
    assert_eq!(run.kind(), PathKind::PitRun);
    assert!(run.length_m() > lane.length_m() + PIT_RUN_LEAD_M);
    let entry = run
        .markers()
        .iter()
        .find(|m| m.kind == MarkerKind::PitEntry)
        .unwrap();
    assert!((entry.s - PIT_RUN_LEAD_M).abs() < 2.0);
    // Boxes can be jumped to on the run, too.
    assert!(run.next_marker(0.0, true, MarkerKind::PitBox).is_some());
}

#[test]
fn a_reversed_track_still_has_working_pit_paths() {
    let mut editor = circuit_with_pit();
    editor.reverse_direction(0).unwrap();
    for kind in PathKind::ALL {
        let path = editor
            .camera_path(kind)
            .unwrap_or_else(|| panic!("no {kind:?} path"));
        assert!(path.length_m() > 0.0);
    }
}

#[test]
fn lane_markers_are_held_within_the_lane() {
    let editor = with_pit();
    let (scene, shape) = editor.pit_scene_and_shape().unwrap();
    let markers = lane_markers(&shape, scene.lane.length() / 2.0);
    assert!(markers.iter().all(|m| m.s <= scene.lane.length() / 2.0));
}
