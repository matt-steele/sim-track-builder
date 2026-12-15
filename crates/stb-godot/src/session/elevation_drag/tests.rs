//! Unit tests for dragging elevation points.

use super::*;
use crate::session::tests::stadium;

/// The stadium with one point at 100 m, and the point as drawn.
fn with_point() -> (Session, ElevationView) {
    let mut s = stadium();
    let at = s.editor().road_frame_at(100.0).expect("frame").position;
    s.add_elevation_at(at).expect("add");
    let view = s.elevation_points().remove(0);
    (s, view)
}

/// A level ray from 40 m to the side of `target` (outside the stadium), aimed at it.
fn from_side(view: &ElevationView, target: Vec3) -> Ray {
    let outward = (view.right - view.left).normalized();
    let eye = Vec3::new(view.centre.x, target.y, view.centre.z) + outward * 40.0;
    Ray::new(eye, target - eye)
}

#[test]
fn dragging_a_knob_raises_its_edge() {
    // Grab the left knob from the side and point 3 m higher: the linked point rises 3 m.
    let (mut s, v) = with_point();
    s.grab_elevation(&v.id, EDGE_LEFT_NAME, &from_side(&v, v.left))
        .unwrap();
    assert!(s.drag_elevation(&from_side(&v, v.left + UP * 3.0)).unwrap());
    let after = &s.elevation_points()[0];
    assert!((after.left_m - 3.0).abs() < 1e-6 && (after.right_m - 3.0).abs() < 1e-6);
    // Ending the drag stops further moves.
    assert!(s.end_elevation_drag());
    assert!(!s.drag_elevation(&from_side(&v, v.left + UP * 9.0)).unwrap());
    assert!(!s.end_elevation_drag());
}

#[test]
fn the_whole_drag_is_one_undo_step() {
    // Several moves in one drag undo together.
    let (mut s, v) = with_point();
    s.grab_elevation(&v.id, EDGE_BOTH, &from_side(&v, v.centre))
        .unwrap();
    for rise in [1.0, 2.0, 4.0] {
        s.drag_elevation(&from_side(&v, v.centre + UP * rise))
            .unwrap();
    }
    s.end_elevation_drag();
    assert!((s.elevation_points()[0].left_m - 4.0).abs() < 1e-6);
    assert!(s.undo());
    assert!(s.elevation_points()[0].left_m.abs() < 1e-9);
}

#[test]
fn split_edges_drag_alone() {
    // With the edges split, the right knob moves only the right edge.
    let (mut s, v) = with_point();
    s.set_elevation_linked(&v.id, false).unwrap();
    s.grab_elevation(&v.id, EDGE_RIGHT_NAME, &from_side(&v, v.right))
        .unwrap();
    s.drag_elevation(&from_side(&v, v.right + UP * -2.0))
        .unwrap();
    let after = &s.elevation_points()[0];
    assert!(after.left_m.abs() < 1e-9 && (after.right_m + 2.0).abs() < 1e-6);
}

#[test]
fn the_chevron_slides_the_point_along_the_road() {
    // Grab the chevron, then point down at the road 40 m further on.
    let (mut s, v) = with_point();
    let down = |p: Vec3| Ray::new(p + UP * 50.0, UP * -1.0);
    s.grab_elevation(&v.id, PART_SLIDE, &down(v.centre))
        .unwrap();
    let ahead = s.editor().road_frame_at(140.0).unwrap().position;
    assert!(s.drag_elevation(&down(ahead)).unwrap());
    assert!((s.elevation_points()[0].s - 140.0).abs() < 0.5);
    // Off the road, or a ray that never meets the plane, leaves the point where it is.
    let grass = ahead + (v.right - v.left).normalized() * 50.0;
    assert!(!s.drag_elevation(&down(grass)).unwrap());
    assert!(!s.drag_elevation(&Ray::new(ahead + UP, UP)).unwrap());
    assert!((s.elevation_points()[0].s - 140.0).abs() < 0.5);
}

#[test]
fn bad_grabs_are_refused() {
    // Unknown point, unknown part, and a ray straight down a knob's axis.
    let (mut s, v) = with_point();
    let side = from_side(&v, v.left);
    assert!(s.grab_elevation("nope", EDGE_LEFT_NAME, &side).is_err());
    assert!(s.grab_elevation(&v.id, "top", &side).is_err());
    let down = Ray::new(v.left + UP * 10.0, UP * -1.0);
    assert!(s.grab_elevation(&v.id, EDGE_LEFT_NAME, &down).is_err());
    assert!(!s.end_elevation_drag());
}

#[test]
fn a_ray_along_the_axis_mid_drag_changes_nothing() {
    // Once grabbed, a ray parallel to the knob's axis gives no answer.
    let (mut s, v) = with_point();
    s.grab_elevation(&v.id, EDGE_LEFT_NAME, &from_side(&v, v.left))
        .unwrap();
    assert!(
        !s.drag_elevation(&Ray::new(v.left + UP * 10.0, UP * -1.0))
            .unwrap()
    );
}

#[test]
fn a_height_past_the_limit_is_refused() {
    // Dragging 5 km up reports the editor's refusal.
    let (mut s, v) = with_point();
    s.grab_elevation(&v.id, EDGE_BOTH, &from_side(&v, v.centre))
        .unwrap();
    assert!(
        s.drag_elevation(&from_side(&v, v.centre + UP * 5000.0))
            .is_err()
    );
}

#[test]
fn knob_places_each_part() {
    // Left and right sit on the edges, both in the middle at the mean height.
    let (_, mut v) = with_point();
    v.left_m = 2.0;
    v.right_m = 4.0;
    assert_eq!(knob(&v, EDGE_LEFT_NAME), Some((v.left, 2.0)));
    assert_eq!(knob(&v, EDGE_RIGHT_NAME), Some((v.right, 4.0)));
    assert_eq!(knob(&v, EDGE_BOTH), Some((v.centre, 3.0)));
    assert_eq!(knob(&v, PART_SLIDE), None);
}

#[test]
fn road_hit_finds_a_raised_road() {
    // Raise the point 12 m, then look down at the road from an angle: the hit is on it.
    let (mut s, v) = with_point();
    s.set_elevation_height(&v.id, EDGE_BOTH, 12.0).unwrap();
    let top = s.editor().road_frame_at(100.0).unwrap().position;
    let eye = top + Vec3::new(30.0, 40.0, 20.0);
    let hit = s.road_hit(&Ray::new(eye, top - eye)).unwrap();
    assert!((hit - top).length() < 0.5, "hit {hit:?} road {top:?}");
    // Looking at the sky, or at the grass beside the road, finds nothing.
    assert!(s.road_hit(&Ray::new(eye, UP)).is_none());
    let grass = top + (v.right - v.left).normalized() * 50.0;
    assert!(s.road_hit(&Ray::new(eye, grass - eye)).is_none());
}
