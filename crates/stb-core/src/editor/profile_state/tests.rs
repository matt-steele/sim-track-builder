//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::pit::test_support::{ROAD_WIDTH_M, ids, stadium_spec};
use crate::surface::RoadSurface;

/// An editor holding the stadium, opened at time 0.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

#[test]
fn each_edit_is_an_undo_step_and_the_layout_holds_still() {
    // Add, preset, pivot, point edits and remove, then undo all the way back.
    let mut editor = editor();
    let samples = editor.layout().samples.clone();
    let id = editor
        .add_profile_slice(Station::new("e1", 0.5), 1_000)
        .unwrap();
    editor
        .set_profile_preset(&id, ProfilePreset::Crowned, 2_000)
        .unwrap();
    editor
        .set_profile_pivot(&id, Pivot::LeftEdge, 3_000)
        .unwrap();
    let point = editor.add_profile_point(&id, 0.5, 4_000).unwrap();
    editor
        .set_profile_point(&id, point, (0.5, 0.03), 5_000)
        .unwrap();
    editor.remove_profile_point(&id, point, 6_000).unwrap();
    editor
        .move_profile_slice(&id, Station::new("e1", 0.6), 7_000)
        .unwrap();
    editor.remove_profile_slice(&id, 8_000).unwrap();
    assert!(editor.document().profile_slices().is_empty());
    assert_eq!(editor.layout().samples, samples);
    for _ in 0..8 {
        assert!(editor.undo());
    }
    assert!(editor.document().profile_slices().is_empty());
}

#[test]
fn a_drag_is_one_undo_step() {
    // Moves of one slice and drags of one point within the merge window merge.
    let mut editor = editor();
    let id = editor
        .add_profile_slice(Station::new("e1", 0.5), 1_000)
        .unwrap();
    for (k, f) in [0.51, 0.52, 0.53].into_iter().enumerate() {
        editor
            .move_profile_slice(&id, Station::new("e1", f), 2_000 + k as u64 * 50)
            .unwrap();
    }
    for (k, h) in [0.01, 0.02, 0.03].into_iter().enumerate() {
        editor
            .set_profile_point(&id, 1, (0.0, h), 3_000 + k as u64 * 50)
            .unwrap();
    }
    assert!(editor.undo());
    assert_eq!(editor.document().profile_slices()[0].shape.points[1].h, 0.0);
    assert!(editor.undo());
    assert_eq!(
        editor.document().profile_slices()[0].at,
        Station::new("e1", 0.5)
    );
}

#[test]
fn the_road_surface_and_preview_follow_the_default_profile() {
    // A crowned default drops the road's edges in the preview frames.
    let mut editor = editor();
    editor.set_default_profile(ProfilePreset::Crowned, 1_000);
    let half = ROAD_WIDTH_M / 2.0;
    let surface = editor.road_surface().unwrap();
    assert!((surface.height(5.0, half, half, half) + 0.02 * half).abs() < 1e-9);
    let frame = editor.road_frame_at(5.0).unwrap();
    assert!((frame.point_at(half).y - frame.position.y + 0.02 * half).abs() < 1e-9);
    assert!(editor.undo());
    assert!(editor.road_surface().unwrap().profile(5.0).is_flat());
}

#[test]
fn pasting_a_shape_is_one_undo_step() {
    // The pasted slice takes the other's shape, and undo puts its own back.
    let mut editor = editor();
    let a = editor
        .add_profile_slice(Station::new("e1", 0.3), 1_000)
        .unwrap();
    let b = editor
        .add_profile_slice(Station::new("e1", 0.7), 2_000)
        .unwrap();
    editor
        .set_profile_preset(&a, ProfilePreset::CamberRight, 3_000)
        .unwrap();
    let shape = editor.document().profile_slices()[0].shape.clone();
    editor.set_profile_shape(&b, shape.clone(), 4_000).unwrap();
    assert_eq!(editor.document().profile_slices()[1].shape, shape);
    assert!(editor.undo());
    assert_ne!(editor.document().profile_slices()[1].shape, shape);
}

#[test]
fn a_duplicate_is_one_undo_step() {
    // Duplicating adds the slice with the source's shape; undo removes just it.
    let mut editor = editor();
    let id = editor
        .add_profile_slice(Station::new("e1", 0.3), 1_000)
        .unwrap();
    editor
        .set_profile_preset(&id, ProfilePreset::Crowned, 2_000)
        .unwrap();
    let copy = editor
        .duplicate_profile_slice(&id, Station::new("e1", 0.7), 3_000)
        .unwrap();
    assert_eq!(
        editor.document().profile_slices()[1]
            .shape
            .matching_preset(),
        Some(ProfilePreset::Crowned)
    );
    assert_ne!(copy, id);
    editor.undo();
    assert_eq!(editor.document().profile_slices().len(), 1);
}
