//! Unit tests for the parent module.
use super::*;
use crate::session::tests::stadium;
use crate::session::wall_edit::tests::road_point;

/// The stadium with a left wall from 40 m to 240 m on the road; returns its id too.
fn with_wall() -> (Session, String) {
    let mut s = stadium();
    let half = s.editor().layout().track_at(10.0).half_width;
    let gap = half + 3.0;
    let (from, to) = (road_point(&s, 40.0, gap), road_point(&s, 240.0, gap));
    let id = s.add_wall_between("concrete", from, to, true).unwrap();
    (s, id)
}

#[test]
fn handle_ids_round_trip_and_ends_do_not_parse() {
    assert_eq!(point_handle("w1", 3), "w1/p3");
    assert_eq!(parse_point_handle("w1/p3"), Some(("w1", 3)));
    assert_eq!(parse_point_handle("w1/start"), None);
    assert_eq!(parse_point_handle("w1/px"), None);
    assert_eq!(parse_point_handle("junk"), None);
}

#[test]
fn a_click_on_the_wall_adds_a_point_that_leaves_it_where_it_was() {
    let (mut s, id) = with_wall();
    let before = s.walls()[0].points.clone();
    let half = s.editor().layout().track_at(10.0).half_width;
    s.add_wall_point_at(&id, road_point(&s, 140.0, half + 3.0))
        .unwrap();
    let view = &s.walls()[0];
    assert_eq!(view.curve_points.len(), 1);
    assert_eq!(view.points.len(), before.len());
    // The point stands on the wall's face, three metres out.
    let at = view.curve_points[0];
    let want = road_point(&s, 140.0, half + 3.0);
    assert!((f64::from(at[0]) - want[0]).abs() < 1.5 && (f64::from(at[1]) - want[1]).abs() < 1.5);
}

#[test]
fn clicks_off_the_wall_or_on_an_unknown_wall_add_nothing() {
    let (mut s, id) = with_wall();
    let half = s.editor().layout().track_at(10.0).half_width;
    assert!(
        s.add_wall_point_at(&id, road_point(&s, 20.0, half + 3.0))
            .is_err()
    );
    assert!(
        s.add_wall_point_at(&id, road_point(&s, 260.0, half + 3.0))
            .is_err()
    );
    assert!(
        s.add_wall_point_at("nope", road_point(&s, 140.0, half))
            .is_err()
    );
}

#[test]
fn dragging_a_point_moves_it_along_and_out_and_a_handle_finds_it() {
    let (mut s, id) = with_wall();
    let half = s.editor().layout().track_at(10.0).half_width;
    s.add_wall_point_at(&id, road_point(&s, 140.0, half + 3.0))
        .unwrap();
    let target = road_point(&s, 150.0, half + 9.0);
    s.move_wall_handle(&point_handle(&id, 0), target).unwrap();
    let p = s.editor().document().walls()[0].points[0].clone();
    assert!((p.offset_m - 9.0).abs() < 0.05, "{}", p.offset_m);
    // The handle under the pointer is the point, not an end.
    let found = s.wall_handle_at(target, 3.0);
    assert_eq!(found, Some(point_handle(&id, 0)));
    assert!(s.move_wall_handle("w1/p9", target).is_err());
}

#[test]
fn a_point_can_be_removed() {
    let (mut s, id) = with_wall();
    let half = s.editor().layout().track_at(10.0).half_width;
    s.add_wall_point_at(&id, road_point(&s, 140.0, half + 3.0))
        .unwrap();
    s.remove_wall_point(&id, 0).unwrap();
    assert!(s.walls()[0].curve_points.is_empty());
    assert!(s.remove_wall_point(&id, 0).is_err());
    assert!(s.wall_point_positions("nope").is_empty());
}

#[test]
fn nothing_is_found_or_moved_where_there_is_no_point() {
    let (mut s, id) = with_wall();
    assert!(s.wall_point_handle_at([1.0e9, 1.0e9], 1.0).is_none());
    assert!(s.move_wall_point("nope", 0, [0.0, 0.0]).is_err());
    assert!(s.move_wall_point(&id, 0, [0.0, 0.0]).is_err());
    assert!(s.remove_wall_point("nope", 0).is_err());
}

#[test]
fn the_nearest_of_several_points_is_the_handle_found() {
    let (mut s, id) = with_wall();
    let half = s.editor().layout().track_at(10.0).half_width;
    s.add_wall_point_at(&id, road_point(&s, 100.0, half + 3.0))
        .unwrap();
    s.add_wall_point_at(&id, road_point(&s, 104.0, half + 3.0))
        .unwrap();
    let near_second = road_point(&s, 104.0, half + 3.0);
    assert_eq!(
        s.wall_handle_at(near_second, 6.0),
        Some(point_handle(&id, 1))
    );
    let near_first = road_point(&s, 100.0, half + 3.0);
    assert_eq!(
        s.wall_handle_at(near_first, 6.0),
        Some(point_handle(&id, 0))
    );
}
