//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::pit::test_support::{ids, stadium_spec};

/// An editor holding the stadium, opened at time 0.
fn editor() -> Editor {
    let mut ed = Editor::default();
    ed.open(
        Document::from_track(stadium_spec(), ids(), FileMeta::default()),
        0,
    )
    .unwrap();
    ed
}

#[test]
fn a_trim_moves_one_edge_and_leaves_the_centreline_and_racing_line_alone() {
    let mut ed = editor();
    let (samples, line) = (
        ed.layout()
            .samples
            .iter()
            .map(|s| (s.pose, s.half_width))
            .collect::<Vec<_>>(),
        ed.racing_line().clone(),
    );
    ed.add_edge_trim(Side::Left, (100.0, 1.5), 1_000).unwrap();
    let now = ed.layout().track_at(100.0);
    assert!((now.trim_left - 1.5).abs() < 0.05);
    assert_eq!(now.trim_right, 0.0);
    let after: Vec<_> = ed
        .layout()
        .samples
        .iter()
        .map(|s| (s.pose, s.half_width))
        .collect();
    assert_eq!(after, samples);
    assert_eq!(*ed.racing_line(), line);
    assert_eq!(ed.edge_trims().len(), 1);
}

#[test]
fn edits_are_undo_steps_and_a_drag_is_one() {
    let mut ed = editor();
    ed.add_edge_trim(Side::Right, (100.0, 1.0), 1_000).unwrap();
    ed.place_edge_trim(0, (110.0, 1.5), 10_000).unwrap();
    ed.place_edge_trim(0, (120.0, 2.0), 10_100).unwrap();
    assert!((ed.layout().track_at(120.0).trim_right - 2.0).abs() < 0.05);
    assert!(ed.undo());
    assert!((ed.layout().track_at(100.0).trim_right - 1.0).abs() < 0.05);
    ed.remove_edge_trim(0, 20_000).unwrap();
    assert_eq!(ed.layout().track_at(100.0).trim_right, 0.0);
    assert!(ed.undo());
    assert!(ed.layout().track_at(100.0).trim_right > 0.5);
    assert!(ed.undo());
    assert!(ed.undo());
    assert!(ed.edge_trims().is_empty());
    assert_eq!(ed.layout().track_at(100.0).trim_right, 0.0);
}

#[test]
fn refused_edits_change_nothing() {
    let mut ed = editor();
    assert!(ed.add_edge_trim(Side::Left, (100.0, 9.0), 1_000).is_err());
    assert!(
        ed.add_edge_trim(Side::Left, (f64::NAN, 1.0), 1_000)
            .is_err()
    );
    assert!(ed.place_edge_trim(0, (100.0, 1.0), 1_000).is_err());
    assert!(ed.place_edge_trim(0, (f64::NAN, 1.0), 1_000).is_err());
    assert!(ed.remove_edge_trim(0, 1_000).is_err());
    assert!(ed.edge_trims().is_empty());
}

#[test]
fn trims_stay_when_the_layout_is_rebuilt() {
    let mut ed = editor();
    ed.add_edge_trim(Side::Left, (100.0, 1.5), 1_000).unwrap();
    ed.append(crate::editor::ElementKind::Straight, 5_000)
        .unwrap();
    assert!((ed.layout().track_at(100.0).trim_left - 1.5).abs() < 0.05);
}
