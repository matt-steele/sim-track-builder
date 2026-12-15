//! Unit tests for the parent module.
use super::*;
use crate::session::runoff::tests::{beside, with_area};
use crate::session::tests::stadium;
use serde_json::json;

/// The handle `id`'s map position.
fn handle(s: &Session, id: &str) -> [f64; 2] {
    let h = s
        .runoff_handles()
        .into_iter()
        .find(|h| h.id == id)
        .expect("handle");
    [f64::from(h.at[0]), f64::from(h.at[1])]
}

/// Half the stadium's road width at its first straight.
fn half(s: &Session) -> f64 {
    s.editor().layout().track_at(150.0).half_width
}

#[test]
fn a_click_beside_the_road_adds_a_trapezoid_on_that_side() {
    let mut s = stadium();
    // Right of the road, closer than the least distance out: the boundary starts there.
    let at = beside(&s, 200.0, -half(&s) - 1.0);
    assert_eq!(s.add_runoff_area_at("sand", at).unwrap(), "a1");
    let area = &s.editor().document().runoff_areas()[0];
    assert_eq!(area.side, stb_core::pit::Side::Right);
    assert_eq!(area.points.len(), 2);
    assert!(area.points.iter().all(|p| p.offset_m == NEW_AREA_MIN_OUT_M));
    assert!(
        s.add_runoff_area_at("lava", at)
            .unwrap_err()
            .contains("lava")
    );
    assert!(s.undo());
    assert!(s.editor().document().runoff_areas().is_empty());
}

#[test]
fn dragging_a_point_moves_it_along_and_out() {
    let mut s = with_area();
    let to = beside(&s, 140.0, half(&s) + 30.0);
    s.move_runoff_handle("a1/0", to).unwrap();
    let info = s.runoff_handle_info("a1/0").unwrap();
    assert!((info.along_m - 140.0).abs() < 0.2 && (info.out_m - 30.0).abs() < 0.2);
    // Dragged onto the road it would sit the least distance out, and the curve from
    // there would cut over the road, so the drag stops where it was.
    let on_road = beside(&s, 140.0, 0.0);
    assert!(s.move_runoff_handle("a1/0", on_road).is_err());
    assert!((s.runoff_handle_info("a1/0").unwrap().out_m - 30.0).abs() < 0.2);
    assert!(s.undo());
    assert!((s.runoff_handle_info("a1/0").unwrap().out_m - 20.0).abs() < 0.1);
}

#[test]
fn dragging_an_anchor_slides_it_along_the_edge() {
    let mut s = with_area();
    let start = handle(&s, "a1/start");
    let to = beside(&s, 110.0, half(&s) + 3.0);
    s.move_runoff_handle("a1/start", to).unwrap();
    assert!((s.runoff_handle_info("a1/start").unwrap().along_m - 110.0).abs() < 0.2);
    let to = beside(&s, 190.0, half(&s));
    s.move_runoff_handle("a1/end", to).unwrap();
    assert!((s.runoff_handle_info("a1/end").unwrap().along_m - 190.0).abs() < 0.2);
    // Within a metre of the start: too short a stretch, so the drag is refused.
    let past = beside(&s, 110.5, half(&s));
    assert!(s.move_runoff_handle("a1/end", past).is_err());
    assert_ne!(handle(&s, "a1/start"), start);
    for bad in ["a1", "a9/start", "a1/9", "a1/x"] {
        assert!(s.move_runoff_handle(bad, start).is_err(), "{bad}");
    }
}

#[test]
fn a_click_on_the_boundary_adds_a_point_between_its_neighbours() {
    let mut s = with_area();
    // Midway between the two points, on the boundary.
    let at = beside(&s, 150.0, half(&s) + 20.0);
    assert_eq!(s.add_runoff_point_at("a1", at).unwrap(), "a1/1");
    let points = &s.editor().document().runoff_areas()[0].points;
    assert_eq!(points.len(), 3);
    assert!((points[1].offset_m - 20.0).abs() < 0.1);
    // Far from the boundary, or on an unknown area.
    let far = beside(&s, 150.0, half(&s) + 60.0);
    assert!(s.add_runoff_point_at("a1", far).is_err());
    assert!(s.add_runoff_point_at("a9", at).is_err());
    assert!(segment_distance((0.0, 1.0), (0.0, 0.0), (0.0, 0.0)) - 1.0 < 1e-12);
}

#[test]
fn points_and_areas_are_removed_renamed_and_restacked() {
    let mut s = with_area();
    s.add_runoff_point_at("a1", beside(&s, 150.0, half(&s) + 20.0))
        .unwrap();
    s.remove_runoff_handle("a1/1").unwrap();
    assert!(s.remove_runoff_handle("a1/start").is_err());
    assert!(s.remove_runoff_handle("nonsense").is_err());
    s.rename_runoff_area("a1", "Turn 1").unwrap();
    assert!(s.rename_runoff_area("a1", "").is_err());
    s.shift_runoff_layer("a1", false).unwrap();
    assert!(s.shift_runoff_layer("a9", false).is_err());
    assert_eq!(s.runoff_areas()[0].name, "Turn 1");
    s.remove_runoff_area("a1").unwrap();
    assert!(s.remove_runoff_area("a1").is_err());
}

#[test]
fn inspector_fields_read_and_write_through() {
    let mut s = with_area();
    assert_eq!(s.runoff_area_fields("a1")[0].value, json!("gravel"));
    assert!(s.runoff_area_fields("a9").is_empty());
    s.set_runoff_area_field("a1", SURFACE_FIELD, &json!("asphalt"))
        .unwrap();
    assert_eq!(s.runoff_views()[0].surface, "asphalt");
    assert!(
        s.set_runoff_area_field("a1", "colour", &json!("red"))
            .is_err()
    );
    assert!(
        s.set_runoff_area_field("a1", SURFACE_FIELD, &json!(3))
            .is_err()
    );
    assert_eq!(s.runoff_point_fields("a1/0").len(), 2);
    assert!(s.runoff_point_fields("a1/start").is_empty());
    assert!(s.runoff_point_fields("a1/7").is_empty());
    s.set_runoff_point_field("a1/0", HEIGHT_OFFSET_FIELD, &json!(1.5))
        .unwrap();
    s.set_runoff_point_field("a1/0", OFFSET_FIELD, &json!(25.0))
        .unwrap();
    let info = s.runoff_handle_info("a1/0").unwrap();
    assert_eq!((info.height_offset_m, info.height_m), (1.5, 1.5));
    assert!((info.out_m - 25.0).abs() < 1e-9);
    assert!(
        s.set_runoff_point_field("a1/0", "colour", &json!(1.0))
            .is_err()
    );
    assert!(
        s.set_runoff_point_field("a1/0", OFFSET_FIELD, &json!("far"))
            .is_err()
    );
    assert!(
        s.set_runoff_point_field("a1/9", OFFSET_FIELD, &json!(2.0))
            .is_err()
    );
    assert!(
        s.set_runoff_point_field("a1/end", OFFSET_FIELD, &json!(2.0))
            .is_err()
    );
}

#[test]
fn stations_wrap_on_a_circuit() {
    let s = stadium();
    let (doc, layout) = (s.editor().document(), s.editor().layout());
    let wrapped = station(-10.0, doc.ids(), layout).unwrap();
    let s_back = station_s(&wrapped, doc.ids(), layout).unwrap();
    assert!((s_back - (layout.length_m - 10.0)).abs() < 1e-6);
    assert!(station(10.0, &[], layout).is_err());
    assert!(no_handle("x").contains('x'));
}
