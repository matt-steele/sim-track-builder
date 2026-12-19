//! Unit tests for the parent module.
use super::*;
use crate::session::tests::stadium;
use crate::session::wall_edit::tests::road_point;

/// The stadium with a concrete wall beside the road, then an armco wall drawn on the
/// map along a 30 m line far from the road with a bend in the middle.
fn with_walls() -> (Session, String) {
    let mut s = stadium();
    let (from, to) = (road_point(&s, 50.0, 12.0), road_point(&s, 150.0, 12.0));
    s.add_wall_between("concrete", from, to, true).unwrap();
    let id = s
        .add_free_wall("armco", &[[500.0, 500.0], [515.0, 510.0], [530.0, 500.0]])
        .unwrap();
    (s, id)
}

#[test]
fn map_walls_follow_road_walls_in_the_list_with_their_own_shape() {
    let (s, id) = with_walls();
    let views = s.walls();
    assert_eq!(views.len(), 2);
    assert!(!views[0].free && views[1].free);
    let w = &views[1];
    assert_eq!((w.id.as_str(), w.number, w.kind), (id.as_str(), 2, "armco"));
    // Both ends have handles, so the curve points are the one between.
    assert_eq!(w.points.len(), 3);
    assert_eq!(w.curve_points, vec![[515.0, 510.0]]);
    assert_eq!((w.side, w.offset_m, w.error.as_str()), ("", 0.0, ""));
    assert!(w.length_m > 30.0 && w.thickness_m > 0.0);
}

#[test]
fn map_walls_and_their_handles_are_picked_near_the_pointer() {
    let (s, id) = with_walls();
    assert_eq!(s.wall_at([507.0, 505.0], 2.0), Some(id.clone()));
    assert_eq!(
        s.wall_handle_at([500.5, 500.0], 2.0),
        Some(format!("{id}/start"))
    );
    assert_eq!(
        s.wall_handle_at([530.0, 499.0], 2.0),
        Some(format!("{id}/end"))
    );
    assert_eq!(
        s.wall_handle_at([515.0, 510.5], 2.0),
        Some(format!("{id}/p1"))
    );
    assert_eq!(s.wall_handle_at([520.0, 520.0], 2.0), None);
}

#[test]
fn points_drag_insert_and_remove_through_the_wall_calls() {
    let (mut s, id) = with_walls();
    s.move_wall_handle(&format!("{id}/start"), [490.0, 500.0])
        .unwrap();
    s.move_wall_handle(&format!("{id}/end"), [540.0, 500.0])
        .unwrap();
    s.move_wall_handle(&format!("{id}/p1"), [515.0, 520.0])
        .unwrap();
    let points = &s.walls()[1].points;
    assert_eq!(
        (points[0], points[1], points[2]),
        ([490.0, 500.0], [515.0, 520.0], [540.0, 500.0])
    );
    assert!(s.move_wall_handle(&format!("{id}/q9"), [0.0, 0.0]).is_err());
    // A click beside the first segment goes between the first two points.
    s.add_wall_point_at(&id, [500.0, 512.0]).unwrap();
    assert_eq!(s.walls()[1].points[1], [500.0, 512.0]);
    s.remove_wall_point(&id, 1).unwrap();
    s.remove_wall_point(&id, 1).unwrap();
    assert!(s.remove_wall_point(&id, 0).is_err());
    assert_eq!(s.walls()[1].points.len(), 2);
    assert!(s.add_wall_point_at("f9", [0.0, 0.0]).is_err());
}

#[test]
fn kind_height_and_removal_pass_to_the_map_wall() {
    let (mut s, id) = with_walls();
    s.set_wall_kind(&id, "catchFence").unwrap();
    assert_eq!(s.walls()[1].kind, "catchFence");
    assert!(s.set_wall_kind(&id, "hedge").is_err());
    s.set_wall_height(&id, 3.0).unwrap();
    assert_eq!(s.walls()[1].height_m, 3.0);
    assert!(s.set_wall_height(&id, 99.0).is_err());
    // A map wall has no side or gap to set.
    assert!(s.set_wall_side(&id, "left").is_err());
    assert!(s.set_wall_offset(&id, 4.0).is_err());
    s.remove_wall(&id).unwrap();
    assert_eq!(s.walls().len(), 1);
    assert!(s.remove_wall(&id).is_err());
}

#[test]
fn bad_adds_are_refused_with_words() {
    let mut s = stadium();
    assert!(s.add_free_wall("hedge", &[[0.0, 0.0], [9.0, 0.0]]).is_err());
    assert!(s.add_free_wall("armco", &[[0.0, 0.0]]).is_err());
    assert!(s.walls().is_empty());
}

#[test]
fn a_wall_is_one_undo_step_and_handle_ids_name_ends_then_points() {
    let (mut s, id) = with_walls();
    assert!(s.undo());
    assert!(s.undo());
    assert!(s.walls().is_empty());
    assert_eq!(free_handle("f1", 0, 3), "f1/start");
    assert_eq!(free_handle("f1", 3, 3), "f1/end");
    assert_eq!(free_handle("f1", 2, 3), "f1/p2");
    assert_eq!(id, "f1");
}

#[test]
fn an_unknown_wall_takes_no_point_and_a_road_curve_point_competes_for_the_pick() {
    let (mut s, id) = with_walls();
    assert!(s.add_free_wall_point_at("f9", [0.0, 0.0]).is_err());
    // A road wall's curve point and a map wall's point on the same spot: the nearer wins.
    let road_id = s.walls()[0].id.clone();
    let middle = road_point(&s, 100.0, 12.0);
    s.add_wall_point_at(&road_id, middle).unwrap();
    s.move_wall_handle(&format!("{id}/start"), [middle[0] + 1.5, middle[1]])
        .unwrap();
    let picked = s.wall_handle_at(middle, 3.0).unwrap();
    assert!(picked.starts_with(&road_id), "{picked}");
}

#[test]
fn the_nearer_of_two_close_map_wall_points_is_picked() {
    let mut s = stadium();
    let id = s
        .add_free_wall("armco", &[[500.0, 500.0], [502.0, 500.0]])
        .unwrap();
    // Both ends are within reach of the pointer; the nearer one wins either way round.
    assert_eq!(
        s.free_wall_handle_at([501.5, 500.0], 3.0).map(|h| h.1),
        Some(format!("{id}/end"))
    );
    assert_eq!(
        s.free_wall_handle_at([500.5, 500.0], 3.0).map(|h| h.1),
        Some(format!("{id}/start"))
    );
}
