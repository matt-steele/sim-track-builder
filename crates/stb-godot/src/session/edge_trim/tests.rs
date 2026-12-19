//! Unit tests for the parent module.
use crate::session::tests::stadium;
use crate::session::wall_edit::tests::road_point;

#[test]
fn a_click_beside_the_road_adds_a_point_that_changes_nothing_until_dragged() {
    let mut s = stadium();
    let half = s.editor().layout().track_at(10.0).half_width;
    let at = road_point(&s, 100.0, half + 2.0);
    let index = s.add_edge_trim_at(at).unwrap();
    assert_eq!(index, 0);
    let v = &s.edge_trims()[0];
    assert_eq!((v.index, v.side), (0, "left"));
    assert!(v.trim_m.abs() < 1e-9);
    assert!(s.add_edge_trim_at(at).is_err(), "two points on one spot");
}

#[test]
fn dragging_a_point_trims_its_edge_in_or_out_and_holds_the_limit() {
    let mut s = stadium();
    let half = s.editor().layout().track_at(10.0).half_width;
    s.add_edge_trim_at(road_point(&s, 100.0, half + 2.0))
        .unwrap();
    s.move_edge_trim(0, road_point(&s, 110.0, half + 1.5))
        .unwrap();
    assert!((s.edge_trims()[0].trim_m - 1.5).abs() < 0.05);
    s.move_edge_trim(0, road_point(&s, 110.0, half - 1.0))
        .unwrap();
    assert!((s.edge_trims()[0].trim_m + 1.0).abs() < 0.05);
    s.move_edge_trim(0, road_point(&s, 110.0, half + 20.0))
        .unwrap();
    assert_eq!(s.edge_trims()[0].trim_m, stb_core::trim::MAX_TRIM_M);
    assert!(s.move_edge_trim(5, [0.0, 0.0]).is_err());
}

#[test]
fn a_point_is_found_under_the_pointer_and_can_be_removed() {
    let mut s = stadium();
    let half = s.editor().layout().track_at(10.0).half_width;
    let at = road_point(&s, 100.0, half + 2.0);
    s.add_edge_trim_at(at).unwrap();
    let on_edge = road_point(&s, 100.0, half);
    assert_eq!(s.edge_trim_at(on_edge, 1.0), Some(0));
    assert_eq!(s.edge_trim_at([1.0e6, 1.0e6], 1.0), None);
    s.remove_edge_trim(0).unwrap();
    assert!(s.edge_trims().is_empty());
    assert!(s.remove_edge_trim(0).is_err());
}

#[test]
fn the_right_edge_has_its_own_points() {
    let mut s = stadium();
    let half = s.editor().layout().track_at(10.0).half_width;
    s.add_edge_trim_at(road_point(&s, 100.0, -(half + 2.0)))
        .unwrap();
    s.move_edge_trim(0, road_point(&s, 100.0, -(half + 1.0)))
        .unwrap();
    let v = &s.edge_trims()[0];
    assert_eq!(v.side, "right");
    assert!((v.trim_m - 1.0).abs() < 0.05);
}

#[test]
fn the_nearest_of_several_points_is_found() {
    let mut s = stadium();
    let half = s.editor().layout().track_at(10.0).half_width;
    s.add_edge_trim_at(road_point(&s, 100.0, half + 2.0))
        .unwrap();
    s.add_edge_trim_at(road_point(&s, 104.0, half + 2.0))
        .unwrap();
    let near_second = road_point(&s, 104.0, half);
    assert_eq!(s.edge_trim_at(near_second, 6.0), Some(1));
    let near_first = road_point(&s, 100.0, half);
    assert_eq!(s.edge_trim_at(near_first, 6.0), Some(0));
}
