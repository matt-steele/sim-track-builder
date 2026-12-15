//! Unit tests for the parent module.
use super::*;
use crate::editor::FileMeta;
use crate::pit::test_support::{STRAIGHT_M, ids, stadium_spec};
use crate::surface::RoadSurface;

/// An editor holding the stadium, opened at time 0.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

/// Heights of the editor's first point.
fn edges(editor: &Editor) -> (f64, f64) {
    let p = &editor.document().elevation_points()[0];
    (p.left_m, p.right_m)
}

#[test]
fn each_edit_is_an_undo_step_and_the_layout_holds_still() {
    // Add, raise, link and remove, then undo all the way back.
    let mut editor = editor();
    let samples = editor.layout().samples.clone();
    let id = editor
        .add_elevation_point(Station::new("e1", 0.5), 3.0, 1_000)
        .unwrap();
    editor
        .set_elevation_height(&id, Edge::Both, 6.0, 2_000)
        .unwrap();
    editor.set_elevation_linked(&id, false, 3_000).unwrap();
    editor.remove_elevation_point(&id, 4_000).unwrap();
    assert!(editor.document().elevation_points().is_empty());
    assert_eq!(editor.layout().samples, samples);
    assert!(editor.undo());
    assert!(!editor.document().elevation_points()[0].linked);
    assert!(editor.undo());
    assert_eq!(edges(&editor), (6.0, 6.0));
    assert!(editor.undo());
    assert_eq!(edges(&editor), (3.0, 3.0));
    assert!(editor.undo());
    assert!(editor.document().elevation_points().is_empty());
}

#[test]
fn a_drag_is_one_undo_step() {
    // Many slides and raises of one point inside the merge window undo together.
    let mut editor = editor();
    let id = editor
        .add_elevation_point(Station::new("e1", 0.5), 0.0, 0)
        .unwrap();
    for k in 1..=5_u32 {
        let now = 10_000 + u64::from(k) * 10;
        editor
            .set_elevation_height(&id, Edge::Left, f64::from(k), now)
            .unwrap();
    }
    for k in 1..=5_u32 {
        let now = 20_000 + u64::from(k) * 10;
        let at = Station::new("e1", 0.5 + f64::from(k) / 100.0);
        editor.move_elevation_point(&id, at, now).unwrap();
    }
    assert!(editor.undo());
    assert_eq!(editor.document().elevation_points()[0].at.fraction, 0.5);
    assert!(editor.undo());
    assert_eq!(edges(&editor), (0.0, 0.0));
}

#[test]
fn refused_and_empty_edits_record_nothing() {
    // A refused edit changes nothing; setting the same height again adds no step.
    let mut editor = editor();
    // Opening the file may itself be a step; compare against that.
    let opened = editor.can_undo();
    assert!(editor.remove_elevation_point("h1", 0).is_err());
    assert_eq!(editor.can_undo(), opened);
    let id = editor
        .add_elevation_point(Station::new("e1", 0.5), 2.0, 0)
        .unwrap();
    editor
        .set_elevation_height(&id, Edge::Both, 2.0, 10_000)
        .unwrap();
    assert!(editor.undo());
    assert_eq!(editor.can_undo(), opened);
}

#[test]
fn the_baseline_follows_the_points() {
    // The editor's baseline passes through its point.
    let mut editor = editor();
    editor
        .add_elevation_point(Station::new("e1", 0.5), 8.0, 0)
        .unwrap();
    let baseline = editor.elevation_baseline().unwrap();
    assert!((baseline.section(STRAIGHT_M / 2.0).right_m - 8.0).abs() < 1e-9);
}

#[test]
fn reversing_keeps_each_point_at_its_place_on_the_road() {
    // A split point a quarter along e1 is at the same plan spot after reversing, edges swapped.
    let mut editor = editor();
    let id = editor
        .add_elevation_point(Station::new("e1", 0.25), 0.0, 0)
        .unwrap();
    editor.set_elevation_linked(&id, false, 0).unwrap();
    editor
        .set_elevation_height(&id, Edge::Left, 4.0, 0)
        .unwrap();
    let spot = |e: &Editor| {
        let p = &e.document().elevation_points()[0];
        let s = crate::layout::station_s(&p.at, e.document().ids(), e.layout()).unwrap();
        let i = e.layout().samples.partition_point(|x| x.s < s);
        let pose = e.layout().samples[i].pose;
        (pose.x, pose.y)
    };
    let before = spot(&editor);
    editor.reverse_direction(10_000).unwrap();
    let after = spot(&editor);
    assert!((before.0 - after.0).hypot(before.1 - after.1) < 1.0);
    assert_eq!(edges(&editor), (0.0, 4.0));
}
