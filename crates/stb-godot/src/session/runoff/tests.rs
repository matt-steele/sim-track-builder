//! Unit tests for the parent module.
use super::*;
use crate::session::NEW_AREA_HALF_SPAN_M;
use crate::session::tests::stadium;
use stb_core::layout::offset_point;

/// The map position `out_m` metres left of the centreline at `s` (negative is right).
pub(crate) fn beside(s: &Session, along: f64, out_m: f64) -> [f64; 2] {
    let pose = s.editor().layout().track_at(along).pose;
    let (x, y) = offset_point(&pose, out_m);
    let m = to_map(x, y);
    [f64::from(m[0]), f64::from(m[1])]
}

/// The stadium with a gravel trap added 20 m out to the left of the first straight.
pub(crate) fn with_area() -> Session {
    let mut s = stadium();
    let half = s.editor().layout().track_at(150.0).half_width;
    let at = beside(&s, 150.0, half + 20.0);
    assert_eq!(s.add_runoff_area_at("gravel", at).expect("area"), "a1");
    s
}

#[test]
fn no_areas_draw_nothing() {
    let s = stadium();
    assert!(s.runoff_views().is_empty() && s.runoff_handles().is_empty());
    assert_eq!(s.runoff_handle_at([0.0, 0.0], 1000.0), None);
    assert_eq!(s.runoff_handle_info("a1/start"), None);
}

#[test]
fn an_area_draws_its_fill_curve_and_knots() {
    let s = with_area();
    let views = s.runoff_views();
    assert_eq!(views.len(), 1);
    let view = &views[0];
    assert_eq!(
        (view.id.as_str(), view.surface, view.layer),
        ("a1", "gravel", 1)
    );
    assert_eq!(view.name, "Gravel trap 1");
    assert!(view.error.is_empty());
    assert!(view.ring.len() > view.outer.len() && view.outer.len() > 4);
    assert_eq!(view.knots.len(), 4);
    assert_eq!(view.knots.first(), view.outer.first());
}

#[test]
fn handles_run_anchor_points_anchor_and_can_be_picked() {
    let s = with_area();
    let handles = s.runoff_handles();
    let ids: Vec<&str> = handles.iter().map(|h| h.id.as_str()).collect();
    assert_eq!(ids, ["a1/start", "a1/0", "a1/1", "a1/end"]);
    assert_eq!(handles[0].kind, KIND_ANCHOR);
    assert_eq!(handles[1].kind, KIND_POINT);
    let at = [f64::from(handles[1].at[0]), f64::from(handles[1].at[1])];
    assert_eq!(s.runoff_handle_at(at, 1.0).as_deref(), Some("a1/0"));
    assert_eq!(s.runoff_handle_at([at[0] + 50.0, at[1]], 1.0), None);
    // With a wide reach the nearest of several wins.
    assert_eq!(s.runoff_handle_at(at, 1000.0).as_deref(), Some("a1/0"));
}

#[test]
fn the_inspector_shows_where_a_handle_is_and_its_heights() {
    let s = with_area();
    let point = s.runoff_handle_info("a1/0").expect("point");
    assert_eq!(
        (point.kind, point.side, point.part.as_str()),
        (KIND_POINT, "left", "0")
    );
    assert_eq!(
        (point.area_name.as_str(), point.surface_label),
        ("Gravel trap 1", "Gravel trap")
    );
    assert_eq!(point.element, "Straight 1");
    assert!((point.along_m - (150.0 - NEW_AREA_HALF_SPAN_M / 2.0)).abs() < 0.5);
    assert!((point.out_m - 20.0).abs() < 0.1);
    assert!(point.height_m.abs() < 1e-9 && point.bank_deg.abs() < 1e-9);
    let anchor = s.runoff_handle_info("a1/end").expect("anchor");
    assert_eq!((anchor.kind, anchor.out_m), (KIND_ANCHOR, 0.0));
    assert!((anchor.along_m - (150.0 + NEW_AREA_HALF_SPAN_M)).abs() < 0.5);
    for bad in ["a1", "a9/0", "a1/7", "a1/x"] {
        assert_eq!(s.runoff_handle_info(bad), None, "{bad}");
    }
}

#[test]
fn a_broken_area_shows_its_reason_and_keeps_its_knots() {
    let mut s = with_area();
    // Shorten the straight under the area: its anchors end up too close together.
    s.set_field(0, "lengthM", serde_json::json!(5.0))
        .expect("shorter");
    let view = &s.runoff_views()[0];
    assert!(!view.error.is_empty(), "the area no longer builds");
    assert!(view.ring.is_empty() && view.outer.is_empty());
    assert_eq!(view.knots.len(), 4);
    assert_eq!(side_name(Side::Right), "right");
    assert_eq!(split_handle("a1/0"), Some(("a1", "0")));
}

#[test]
fn areas_list_from_the_bottom_of_the_stack() {
    let mut s = with_area();
    let half = s.editor().layout().track_at(150.0).half_width;
    let at = beside(&s, 150.0, half + 8.0);
    s.add_runoff_area_at("asphalt", at).expect("second");
    let names: Vec<&str> = s.runoff_areas().iter().map(|a| a.id.as_str()).collect();
    assert_eq!(names, ["a1", "a2"]);
    s.shift_runoff_layer("a1", true).expect("up");
    let views: Vec<String> = s.runoff_views().into_iter().map(|v| v.id).collect();
    assert_eq!(views, ["a2", "a1"]);
}

#[test]
fn an_area_reports_its_corner_and_where_it_is_along_the_lap() {
    let s = with_area();
    let view = &s.runoff_views()[0];
    // The area sits beside the first straight, which is nearest a corner of the stadium.
    assert!(view.corner >= 1);
    assert!((view.along_m - 150.0).abs() < 30.0, "{}", view.along_m);
}
