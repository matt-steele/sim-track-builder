//! Unit tests for the parent module.
use super::*;
use crate::session::tests::stadium;

/// The stadium with one armco wall along a 30 m line far from the road.
fn with_wall() -> (Session, String) {
    let mut s = stadium();
    let id = s
        .add_free_wall("armco", &[[500.0, 500.0], [530.0, 500.0]])
        .unwrap();
    (s, id)
}

#[test]
fn a_wall_is_viewed_with_its_line_and_numbers() {
    let (s, id) = with_wall();
    let views = s.free_walls();
    assert_eq!(views.len(), 1);
    let w = &views[0];
    assert_eq!((w.id.as_str(), w.number, w.kind), (id.as_str(), 1, "armco"));
    assert_eq!(w.label, "Armco");
    assert_eq!(w.points, vec![[500.0, 500.0], [530.0, 500.0]]);
    assert!((w.length_m - 30.0).abs() < 1e-9);
    assert!(w.thickness_m > 0.0 && w.height_m > 0.0);
}

#[test]
fn walls_and_points_are_picked_near_the_pointer() {
    let (s, id) = with_wall();
    assert_eq!(s.free_wall_at([515.0, 501.0], 2.0), Some(id.clone()));
    assert_eq!(s.free_wall_at([515.0, 520.0], 2.0), None);
    assert_eq!(
        s.free_wall_handle_at([531.0, 500.0], 2.0),
        Some(format!("{id}/1"))
    );
    assert_eq!(s.free_wall_handle_at([515.0, 500.0], 2.0), None);
}

#[test]
fn bad_adds_and_handles_are_refused_with_words() {
    let mut s = stadium();
    assert!(s.add_free_wall("hedge", &[[0.0, 0.0], [9.0, 0.0]]).is_err());
    assert!(s.add_free_wall("armco", &[[0.0, 0.0]]).is_err());
    assert!(s.move_free_wall_handle("nope", [0.0, 0.0]).is_err());
    assert!(s.move_free_wall_handle("f1/x", [0.0, 0.0]).is_err());
    assert!(s.free_walls().is_empty());
    assert!(s.add_free_wall_point_at("f9", [0.0, 0.0]).is_err());
}

#[test]
fn points_drag_insert_and_remove_as_undo_steps() {
    let (mut s, id) = with_wall();
    s.move_free_wall_handle(&format!("{id}/1"), [540.0, 500.0])
        .unwrap();
    assert_eq!(s.free_walls()[0].points[1], [540.0, 500.0]);
    // A point beside the middle goes between the two; one beyond the end goes after it.
    s.add_free_wall_point_at(&id, [520.0, 510.0]).unwrap();
    assert_eq!(s.free_walls()[0].points.len(), 3);
    assert_eq!(s.free_walls()[0].points[1], [520.0, 510.0]);
    s.remove_free_wall_point(&id, 1).unwrap();
    assert_eq!(s.free_walls()[0].points.len(), 2);
    assert!(s.remove_free_wall_point(&id, 0).is_err());
    assert!(s.undo());
}

#[test]
fn kind_height_and_removal() {
    let (mut s, id) = with_wall();
    s.set_free_wall_kind(&id, "catchFence").unwrap();
    assert_eq!(s.free_walls()[0].kind, "catchFence");
    assert!(s.set_free_wall_kind(&id, "hedge").is_err());
    s.set_free_wall_height(&id, 3.0).unwrap();
    assert_eq!(s.free_walls()[0].height_m, 3.0);
    assert!(s.set_free_wall_height(&id, 99.0).is_err());
    s.remove_free_wall(&id).unwrap();
    assert!(s.free_walls().is_empty());
    assert!(s.remove_free_wall(&id).is_err());
}

#[test]
fn handles_split_into_wall_and_point() {
    assert_eq!(parse_handle("f2/7"), Ok(("f2", 7)));
    assert!(parse_handle("f2").is_err());
}
