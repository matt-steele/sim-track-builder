//! Unit tests for elevation points in the session.

use super::*;
use crate::session::tests::stadium;

/// The world point on the stadium's road centre at plan distance `s`.
fn on_road(s: &Session, at: f64) -> Vec3 {
    s.editor().road_frame_at(at).expect("frame").position
}

/// The stadium with one point added at 100 m, returning its id.
fn with_point() -> (Session, String) {
    let mut s = stadium();
    let at = on_road(&s, 100.0);
    let id = s.add_elevation_at(at).expect("add");
    (s, id)
}

#[test]
fn a_new_track_has_no_points_and_a_level_closed_road() {
    // The stadium closes, and with no points every frame is at height 0.
    let s = stadium();
    assert!(s.elevation_points().is_empty());
    let (frames, closed) = s.road_3d().unwrap();
    assert!(closed && frames.len() > 100);
    assert!(frames.iter().all(|f| f.position.y.abs() < 1e-9));
}

#[test]
fn road_spot_finds_the_road_and_refuses_the_grass() {
    // The centre and the kerb line (within the grace) are on the road; 50 m outside is
    // not (50 m to the left is the far straight).
    let s = stadium();
    let spot = s.road_spot(on_road(&s, 100.0)).unwrap();
    assert!((spot - 100.0).abs() < 0.5);
    let f = s.editor().road_frame_at(100.0).unwrap();
    let kerb = f.position + f.side * (f.half_width_left + ROAD_GRACE_M / 2.0);
    assert!(s.road_spot(kerb).is_some());
    assert!(s.road_spot(f.position + f.side * -50.0).is_none());
}

#[test]
fn adding_a_point_keeps_the_road_height_and_shows_both_edges() {
    // A new point sits at the current height (0), so the road does not move.
    let (s, id) = with_point();
    let views = s.elevation_points();
    assert_eq!(views.len(), 1);
    let v = &views[0];
    assert_eq!(v.id, id);
    assert!((v.s - 100.0).abs() < 0.5 && v.linked);
    assert!(v.left_m.abs() < 1e-9 && v.right_m.abs() < 1e-9);
    // The edges lie a half width either side of the centre, across the heading.
    let width = (v.left - v.right).length();
    assert!((width - 2.0 * s.editor().layout().track_at(v.s).half_width).abs() < 1e-6);
    assert!(v.heading.dot(v.left - v.right).abs() < 1e-6);
    assert!((v.centre - on_road(&s, v.s)).length() < 1e-6);
}

#[test]
fn adding_off_the_road_is_refused() {
    // A click on the grass gives the UI a message instead of a point.
    let mut s = stadium();
    let f = s.editor().road_frame_at(100.0).unwrap();
    assert!(s.add_elevation_at(f.position + f.side * -50.0).is_err());
    assert!(
        s.slide_elevation("h1", f.position + f.side * -50.0)
            .is_err()
    );
}

#[test]
fn raising_a_point_lifts_the_road_and_the_long_section() {
    // Linked edges move together; the road and strip pass through the new height.
    let (mut s, id) = with_point();
    s.set_elevation_height(&id, EDGE_BOTH, 10.0).unwrap();
    let v = &s.elevation_points()[0];
    assert!((v.left_m - 10.0).abs() < 1e-9 && (v.right_m - 10.0).abs() < 1e-9);
    assert!((on_road(&s, v.s).y - 10.0).abs() < 1e-6);
    let strip = s.long_section(50);
    assert_eq!(strip.len(), 50);
    assert!(
        strip.iter().all(|p| (p[1] - 10.0).abs() < 1e-6),
        "one point: level at 10 m"
    );
    assert!(strip[0][0].abs() < 1e-9);
    assert!((strip[49][0] - s.editor().layout().length_m).abs() < 1e-6);
    // Too few samples still gives both ends.
    assert_eq!(s.long_section(0).len(), 2);
}

#[test]
fn split_edges_take_their_own_heights() {
    // Unlinking lets the left edge rise alone; an unknown edge is refused.
    let (mut s, id) = with_point();
    s.set_elevation_linked(&id, false).unwrap();
    s.set_elevation_height(&id, EDGE_LEFT_NAME, 2.0).unwrap();
    s.set_elevation_height(&id, EDGE_RIGHT_NAME, -1.0).unwrap();
    let v = &s.elevation_points()[0];
    assert!(!v.linked);
    assert!((v.left_m - 2.0).abs() < 1e-9 && (v.right_m + 1.0).abs() < 1e-9);
    assert!(v.left.y > v.right.y, "the road banks towards the low edge");
    assert!(s.set_elevation_height(&id, "middle", 1.0).is_err());
}

#[test]
fn grades_wrap_round_a_circuit() {
    // Two points 100 m apart: up 5 m on the way out, back down round the rest of the lap.
    let (mut s, first) = with_point();
    let second = s.add_elevation_at(on_road(&s, 200.0)).unwrap();
    s.set_elevation_height(&second, EDGE_BOTH, 5.0).unwrap();
    let views = s.elevation_points();
    assert_eq!(views[0].id, first);
    let run = views[1].s - views[0].s;
    assert!((views[0].grade_out - 5.0 / run).abs() < 1e-9);
    assert!((views[1].grade_in - views[0].grade_out).abs() < 1e-12);
    let back = s.editor().layout().length_m - run;
    assert!((views[1].grade_out + 5.0 / back).abs() < 1e-9);
    assert!((views[0].grade_in - views[1].grade_out).abs() < 1e-12);
}

#[test]
fn an_open_track_has_no_grade_past_its_ends() {
    // Open the stadium: the last point has no grade out and the first none in.
    let (mut s, _) = with_point();
    s.add_elevation_at(on_road(&s, 200.0)).unwrap();
    s.set_closed(false).unwrap();
    let views = s.elevation_points();
    assert_eq!(views.len(), 2);
    assert!(views[0].grade_in.abs() < 1e-12 && views[1].grade_out.abs() < 1e-12);
    assert!(!s.road_3d().unwrap().1);
}

#[test]
fn sliding_and_removing_a_point() {
    // Slide the point 50 m on, then remove it; a second remove is refused.
    let (mut s, id) = with_point();
    s.slide_elevation(&id, on_road(&s, 150.0)).unwrap();
    assert!((s.elevation_points()[0].s - 150.0).abs() < 0.5);
    s.remove_elevation(&id).unwrap();
    assert!(s.elevation_points().is_empty());
    assert!(s.remove_elevation(&id).is_err());
    assert!(s.set_elevation_linked(&id, false).is_err());
}

#[test]
fn edge_names_and_grade_helpers() {
    // Every UI edge name maps to its edge; no run gives a level grade.
    assert_eq!(edge_of(EDGE_BOTH), Ok(Edge::Both));
    assert_eq!(edge_of(EDGE_LEFT_NAME), Ok(Edge::Left));
    assert_eq!(edge_of(EDGE_RIGHT_NAME), Ok(Edge::Right));
    assert!(edge_of("up").is_err());
    let (s, _) = with_point();
    let v = s.elevation_points().remove(0);
    let mut high = v.clone();
    high.left_m = 4.0;
    high.right_m = 4.0;
    assert!((grade(&v, &high, 20.0) - 0.2).abs() < 1e-12);
    assert!(grade(&v, &high, 0.0).abs() < 1e-12);
}

#[test]
fn station_at_finds_the_element_under_a_distance() {
    // 10 m along the stadium is a thirtieth of the way into its first, 300 m straight.
    let st = stadium().station_at(10.0).unwrap();
    assert!((st.fraction - 10.0 / 300.0).abs() < 1e-9);
}

#[test]
fn road_shapes_are_empty_until_the_land_has_a_default_shape() {
    use stb_core::terrain::SeamShape;
    let mut s = stadium();
    let (frames, _) = s.road_3d().unwrap();
    assert!(s.road_shapes(&frames).is_empty());
    // With a default every frame gets its shape.
    let shape = SeamShape {
        hold_m: 5.0,
        falloff_m: 6.0,
    };
    s.editor.set_land_shape(Some(shape), 1).unwrap();
    let shapes = s.road_shapes(&frames);
    assert_eq!(shapes.len(), frames.len());
    assert!(shapes.iter().all(|p| *p == Some(shape)));
}
