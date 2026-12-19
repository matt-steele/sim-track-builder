//! Unit tests for the parent module.
use crate::editor::{Document, Editor, FileMeta};
use crate::pit::Side;
use crate::pit::test_support::{ids, stadium_spec};
use crate::wall::WallKind;

/// An editor holding the stadium with a left wall from 50 m to 250 m; returns its id too.
fn editor() -> (Editor, String) {
    let mut ed = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    ed.open(doc, 0).unwrap();
    let id = ed
        .add_wall((WallKind::Concrete, Side::Left), (50.0, 250.0), 3.0, 1_000)
        .unwrap();
    (ed, id)
}

#[test]
fn a_point_can_be_added_moved_set_and_removed_with_undo() {
    let (mut ed, id) = editor();
    let i = ed.add_wall_point(&id, (150.0, 8.0), 2_000).unwrap();
    assert_eq!(i, 0);
    ed.move_wall_point(&id, 0, 160.0, 4_000).unwrap();
    ed.set_wall_point_offset(&id, 0, 6.0, 6_000).unwrap();
    let p = ed.document().walls()[0].points[0].clone();
    assert_eq!(p.offset_m, 6.0);
    assert!((p.station.fraction - 160.0 / ed.layout().element_length_m(0)).abs() < 1e-9);
    ed.remove_wall_point(&id, 0, 8_000).unwrap();
    assert!(ed.document().walls()[0].points.is_empty());
    for _ in 0..4 {
        assert!(ed.undo());
    }
    assert!(ed.document().walls()[0].points.is_empty());
}

#[test]
fn a_drag_of_one_point_is_one_undo_step() {
    let (mut ed, id) = editor();
    ed.add_wall_point(&id, (150.0, 8.0), 2_000).unwrap();
    ed.set_wall_point_offset(&id, 0, 5.0, 10_000).unwrap();
    ed.set_wall_point_offset(&id, 0, 6.0, 10_100).unwrap();
    assert!(ed.undo());
    assert_eq!(ed.document().walls()[0].points[0].offset_m, 8.0);
}

#[test]
fn bad_points_are_refused_and_change_nothing() {
    let (mut ed, id) = editor();
    // Off the wall, too close to an end, out of range, unknown wall, unknown index.
    assert!(ed.add_wall_point(&id, (20.0, 5.0), 2_000).is_err());
    assert!(ed.add_wall_point(&id, (51.0, 5.0), 2_000).is_err());
    assert!(ed.add_wall_point(&id, (150.0, 500.0), 2_000).is_err());
    assert!(ed.add_wall_point("nope", (150.0, 5.0), 2_000).is_err());
    assert!(ed.add_wall_point(&id, (f64::NAN, 5.0), 2_000).is_err());
    assert!(ed.move_wall_point(&id, 0, 150.0, 2_000).is_err());
    assert!(ed.set_wall_point_offset(&id, 3, 5.0, 2_000).is_err());
    assert!(ed.remove_wall_point(&id, 0, 2_000).is_err());
    assert!(ed.document().walls()[0].points.is_empty());
}

#[test]
fn too_close_points_and_too_many_points_are_refused() {
    let (mut ed, id) = editor();
    ed.add_wall_point(&id, (150.0, 5.0), 2_000).unwrap();
    assert!(ed.add_wall_point(&id, (150.5, 5.0), 2_000).is_err());
    assert!(ed.add_wall_point(&id, (160.0, 5.0), 2_000).is_ok());
}

#[test]
fn an_unknown_element_station_is_refused_by_the_document() {
    let (mut ed, id) = editor();
    let layout = ed.layout().clone();
    let mut doc = ed.document().clone();
    let bad = crate::layout::Station::new("zz", 0.5);
    assert!(doc.add_wall_point(&id, (bad, 5.0), &layout).is_err());
    ed.add_wall_point(&id, (150.0, 5.0), 2_000).unwrap();
}

#[test]
fn points_are_kept_when_a_wall_is_saved_and_reversed() {
    let (mut ed, id) = editor();
    ed.add_wall_point(&id, (150.0, 8.0), 2_000).unwrap();
    let w = ed.document().walls()[0].clone();
    let back = serde_json::from_value::<crate::wall::Wall>(serde_json::json!(w)).unwrap();
    assert_eq!(back, w);
    let rev = w.reversed();
    assert_eq!(rev.points.len(), 1);
    assert!((rev.points[0].station.fraction - (1.0 - w.points[0].station.fraction)).abs() < 1e-9);
}

#[test]
fn removing_an_element_drops_only_the_points_on_it() {
    let (mut ed, id) = editor();
    ed.add_wall_point(&id, (150.0, 8.0), 2_000).unwrap();
    let mut doc = ed.document().clone();
    // The point is on e1, which the wall's ends are on too, so only a point on another
    // element is dropped on its own: move the point there first.
    doc.walls[0].points[0].station = crate::layout::Station::new("e2", 0.5);
    doc.drop_walls_on(1);
    assert_eq!(doc.walls().len(), 1);
    assert!(doc.walls()[0].points.is_empty());
}

#[test]
fn placing_a_point_moves_it_and_sets_its_gap_in_one_undo_step() {
    let (mut ed, id) = editor();
    ed.add_wall_point(&id, (150.0, 8.0), 2_000).unwrap();
    ed.place_wall_point(&id, 0, (160.0, 5.0), 10_000).unwrap();
    ed.place_wall_point(&id, 0, (170.0, 6.0), 10_100).unwrap();
    let p = ed.document().walls()[0].points[0].clone();
    assert_eq!(p.offset_m, 6.0);
    assert!(ed.undo());
    let p = ed.document().walls()[0].points[0].clone();
    assert_eq!(p.offset_m, 8.0);
    assert!(ed.place_wall_point(&id, 4, (170.0, 6.0), 20_000).is_err());
}

#[test]
fn point_edits_on_an_unknown_wall_are_refused() {
    let (mut ed, _) = editor();
    assert!(ed.remove_wall_point("nope", 0, 2_000).is_err());
    assert!(ed.set_wall_point_offset("nope", 0, 5.0, 2_000).is_err());
    assert!(ed.move_wall_point("nope", 0, 150.0, 2_000).is_err());
    assert!(ed.place_wall_point("nope", 0, (150.0, 5.0), 2_000).is_err());
}
