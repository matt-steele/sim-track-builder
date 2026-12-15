//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::layout::Station;
use crate::pit::test_support::{STRAIGHT_M, ids, stadium_spec};

/// An editor holding the stadium circuit with a 6 m point half way along e1.
fn hill() -> Editor {
    let mut editor = Editor::default();
    editor
        .open(
            Document::from_track(stadium_spec(), ids(), FileMeta::default()),
            0,
        )
        .unwrap();
    editor
        .add_elevation_point(Station::new("e1", 0.5), 6.0, 0)
        .unwrap();
    editor
}

#[test]
fn a_circuits_frames_skip_the_repeated_end_and_follow_the_heights() {
    // Frames every 2 m or so round the lap, all 6 m up (one point is a level road).
    let editor = hill();
    let frames = editor.road_frames().unwrap();
    let layout = editor.layout();
    let expected = (layout.length_m / PREVIEW_STEP_M).round() as usize;
    assert!(
        frames.len().abs_diff(expected) <= 1,
        "{} vs {expected}",
        frames.len()
    );
    assert!(frames.last().unwrap().distance < layout.length_m);
    assert!(frames.iter().all(|f| (f.position.y - 6.0).abs() < 1e-9));
}

#[test]
fn an_open_sections_frames_reach_its_end() {
    // The default document is open: its last frame is the layout's end.
    let editor = Editor::default();
    let frames = editor.road_frames().unwrap();
    assert_eq!(frames.last().unwrap().distance, editor.layout().length_m);
    assert!(frames.iter().all(|f| f.position.y == 0.0));
}

#[test]
fn the_frame_at_a_place_matches_the_point_there() {
    // At the point, the road is at its height and the plan position is the layout's.
    let editor = hill();
    let f = editor.road_frame_at(STRAIGHT_M / 2.0).unwrap();
    assert!((f.position.y - 6.0).abs() < 1e-9);
    let flat = editor.layout().track_at(STRAIGHT_M / 2.0).frame();
    assert!((f.position.x - flat.position.x).abs() < 1e-9);
}
