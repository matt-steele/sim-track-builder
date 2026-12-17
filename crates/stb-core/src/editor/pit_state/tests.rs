//! Unit tests for the editor's pit lane edits and their undo steps.

use serde_json::json;

use super::*;
use crate::pit::PitWarning;

/// A first straight long enough for a new lane's default boxes and blends, metres.
const ROOMY_STRAIGHT_M: f64 = 400.0;

/// An editor with a pit lane beside element 0 (a long straight), added at time 0.
fn editor() -> Editor {
    let mut editor = Editor::default();
    editor
        .set_field(0, "lengthM", json!(ROOMY_STRAIGHT_M), 0)
        .unwrap();
    editor.add_pit_lane(0, 0).unwrap();
    editor
}

/// The editor's pit lane.
fn pit(editor: &Editor) -> &crate::pit::PitLaneSpec {
    editor.document().pit_lane().unwrap()
}

#[test]
fn names_are_stable() {
    assert_eq!(end_name(PitEnd::Entry), "entry");
    assert_eq!(end_name(PitEnd::Exit), "exit");
    assert_eq!(place_name(PitPlace::Body), "body");
    assert_eq!(place_name(PitPlace::Merge(PitEnd::Exit)), "exit");
}

#[test]
fn adding_and_removing_are_undo_steps_that_leave_the_track_still() {
    let mut editor = Editor::default();
    let before = editor.layout().samples.clone();
    editor.add_pit_lane(0, 0).unwrap();
    assert_eq!(editor.layout().samples, before);
    editor.remove_pit_lane(10_000).unwrap();
    assert!(editor.document().pit_lane().is_none());
    assert!(editor.undo());
    assert!(editor.document().pit_lane().is_some());
    assert!(editor.undo());
    assert!(editor.document().pit_lane().is_none());
}

#[test]
fn body_edits_go_through_the_editor() {
    let mut editor = editor();
    editor
        .insert_pit_element(ElementKind::Corner, 1, 10_000)
        .unwrap();
    editor
        .change_pit_kind(1, ElementKind::Straight, 20_000)
        .unwrap();
    editor
        .set_pit_field(0, "lengthM", json!(120.0), 30_000)
        .unwrap();
    assert_eq!(pit(&editor).elements.len(), 2);
    editor.remove_pit_element(1, 40_000).unwrap();
    assert_eq!(pit(&editor).elements.len(), 1);
    assert!(editor.remove_pit_element(0, 50_000).is_err());
}

#[test]
fn a_drag_of_a_place_is_one_undo_step() {
    let mut editor = editor();
    let before = pit(&editor).entry.at.station.fraction;
    for (i, fraction) in [0.1, 0.2, 0.3].into_iter().enumerate() {
        let now = 10_000 + i as u64 * 50;
        editor
            .set_pit_place(
                PitPlace::Merge(PitEnd::Entry),
                0,
                fraction,
                Side::Right,
                now,
            )
            .unwrap();
    }
    assert_eq!(pit(&editor).entry.at.station.fraction, 0.3);
    assert!(editor.undo());
    assert_eq!(pit(&editor).entry.at.station.fraction, before);
}

#[test]
fn settings_merge_while_typing() {
    let mut editor = editor();
    editor
        .set_pit_setting("/boxes/count", json!(5), 10_000)
        .unwrap();
    editor
        .set_pit_setting("/boxes/count", json!(6), 10_050)
        .unwrap();
    assert_eq!(pit(&editor).boxes.count, 6);
    assert!(editor.undo());
    assert_eq!(pit(&editor).boxes.count, crate::scene::DEFAULT_PIT_BOXES);
}

#[test]
fn blend_points_go_through_the_editor() {
    let mut editor = editor();
    let id = editor
        .add_blend_point(PitEnd::Exit, 0.5, 1.0, 10_000)
        .unwrap();
    assert_eq!(id, "n1");
    editor
        .move_blend_point(PitEnd::Exit, &id, 0.4, 2.0, 20_000)
        .unwrap();
    assert_eq!(pit(&editor).exit.points[0].offset_m, 2.0);
    editor
        .remove_blend_point(PitEnd::Exit, &id, 30_000)
        .unwrap();
    assert!(pit(&editor).exit.points.is_empty());
    editor
        .add_blend_point(PitEnd::Exit, 0.5, 1.0, 40_000)
        .unwrap();
    editor.reset_blend(PitEnd::Exit, 50_000).unwrap();
    assert!(pit(&editor).exit.points.is_empty());
    // A failed add returns the error and records nothing.
    assert!(
        editor
            .add_blend_point(PitEnd::Exit, 2.0, 0.0, 60_000)
            .is_err()
    );
}

#[test]
fn the_pit_shape_follows_the_document() {
    let mut editor = Editor::default();
    assert!(editor.pit_shape().is_none());
    editor.add_pit_lane(0, 0).unwrap();
    let shape = editor.pit_shape().unwrap().unwrap();
    assert!(shape.length_m > 0.0);
    assert!(!shape.boxes.is_empty());
}

#[test]
fn an_anchor_drag_is_one_undo_step() {
    let mut editor = editor();
    editor
        .move_pit_anchor(0, 0.3, Side::Right, 20.0, 10_000)
        .unwrap();
    editor
        .move_pit_anchor(0, 0.35, Side::Right, 25.0, 10_050)
        .unwrap();
    assert_eq!(pit(&editor).anchor.gap_m, 25.0);
    assert!(editor.undo());
    assert_eq!(pit(&editor).anchor.gap_m, crate::pit::DEFAULT_GAP_M);
}

#[test]
fn a_merge_place_is_its_element_and_metres_along() {
    let mut editor = editor();
    editor
        .set_pit_place(
            PitPlace::Merge(PitEnd::Exit),
            0,
            0.5,
            crate::pit::Side::Left,
            0,
        )
        .unwrap();
    let (index, metres) = editor.pit_merge_place(PitEnd::Exit).unwrap();
    assert_eq!(index, 0);
    assert!((metres - editor.layout().element_length_m(0) / 2.0).abs() < 1e-9);
    assert!(Editor::default().pit_merge_place(PitEnd::Entry).is_none());
}

#[test]
fn a_pit_lane_on_a_very_short_straight_warns() {
    // A first straight too short even to squeeze a lane onto: it runs far past it (T-261).
    let mut editor = Editor::default();
    editor.set_field(0, "lengthM", json!(20.0), 0).unwrap();
    editor.add_pit_lane(0, 1).unwrap();
    let shape = editor.pit_shape().unwrap().unwrap();
    assert!(
        shape
            .warnings
            .iter()
            .any(|w| matches!(w, PitWarning::ShortStraight { .. })),
        "{:?}",
        shape.warnings
    );
}

#[test]
fn a_pit_lane_on_a_long_straight_does_not_warn() {
    let mut editor = Editor::default();
    editor.set_field(0, "lengthM", json!(400.0), 0).unwrap();
    editor.add_pit_lane(0, 1).unwrap();
    let long = editor.pit_shape().unwrap().unwrap();
    assert!(
        !long
            .warnings
            .iter()
            .any(|w| matches!(w, PitWarning::ShortStraight { .. })),
        "{:?}",
        long.warnings
    );
}
