//! Unit tests for the parent module.
use super::*;
use crate::session::runoff::tests::beside;
use crate::session::tests::stadium;
use serde_json::json;
use stb_core::editor::WIDTH_FIELD;
use stb_core::pit::Side;

/// Half the stadium's road width at its first straight.
fn half(s: &Session) -> f64 {
    s.editor().layout().track_at(150.0).half_width
}

#[test]
fn two_clicks_add_a_band_on_the_first_clicks_side_at_an_even_width() {
    let mut s = stadium();
    let from = beside(&s, 100.0, half(&s) + 2.0);
    let to = beside(&s, 220.0, half(&s) + 8.0);
    let id = s.add_runoff_band_at("grass", 6.0, (from, to)).unwrap();
    assert_eq!(id, "a1");
    let area = &s.editor().document().runoff_areas()[0];
    assert_eq!(area.side, Side::Left);
    assert!(area.points.iter().all(|p| p.offset_m == 6.0));
    let start = s.runoff_handle_info("a1/start").unwrap();
    let end = s.runoff_handle_info("a1/end").unwrap();
    assert!(
        (start.along_m - 100.0).abs() < 0.2 && (end.along_m - 220.0).abs() < 0.2,
        "{} {}",
        start.along_m,
        end.along_m
    );
    assert!(s.undo());
    assert!(s.editor().document().runoff_areas().is_empty());
}

#[test]
fn clicking_the_end_first_marks_the_same_stretch() {
    let mut s = stadium();
    let (a, b) = (
        beside(&s, 220.0, -half(&s) - 3.0),
        beside(&s, 100.0, -half(&s) - 3.0),
    );
    s.add_runoff_band_at("gravel", 4.0, (a, b)).unwrap();
    let area = &s.editor().document().runoff_areas()[0];
    assert_eq!(area.side, Side::Right);
    let start = s.runoff_handle_info("a1/start").unwrap();
    assert!((start.along_m - 100.0).abs() < 0.2);
}

#[test]
fn driving_order_takes_the_shorter_way_round_a_circuit() {
    let s = stadium();
    let layout = s.editor().layout();
    let lap = layout.length_m;
    assert_eq!(driving_order(10.0, 50.0, layout), (10.0, 50.0));
    assert_eq!(driving_order(50.0, 10.0, layout), (10.0, 50.0));
    // Either side of the start line: the band runs through it.
    assert_eq!(driving_order(lap - 20.0, 20.0, layout), (lap - 20.0, 20.0));
    assert_eq!(driving_order(20.0, lap - 20.0, layout), (lap - 20.0, 20.0));
}

#[test]
fn driving_order_on_an_open_section_puts_the_smaller_first() {
    let mut s = stadium();
    s.set_closed(false).unwrap();
    let layout = s.editor().layout();
    assert_eq!(driving_order(50.0, 10.0, layout), (10.0, 50.0));
    assert_eq!(driving_order(10.0, 50.0, layout), (10.0, 50.0));
}

#[test]
fn unknown_surfaces_and_bad_bands_are_refused_as_text() {
    let mut s = stadium();
    let from = beside(&s, 100.0, half(&s) + 2.0);
    let to = beside(&s, 200.0, half(&s) + 2.0);
    assert!(
        s.add_runoff_band_at("lava", 6.0, (from, to))
            .unwrap_err()
            .contains("lava")
    );
    assert!(s.add_runoff_band_at("sand", 0.0, (from, to)).is_err());
    assert!(s.add_runoff_band_at("sand", 6.0, (from, from)).is_err());
    assert!(s.editor().document().runoff_areas().is_empty());
}

#[test]
fn the_width_field_evens_out_an_area() {
    let mut s = stadium();
    let from = beside(&s, 100.0, half(&s) + 2.0);
    let to = beside(&s, 200.0, half(&s) + 2.0);
    s.add_runoff_band_at("sand", 6.0, (from, to)).unwrap();
    s.set_runoff_area_field("a1", WIDTH_FIELD, &json!(10.0))
        .unwrap();
    assert_eq!(s.runoff_area_fields("a1")[1].value, json!(10.0));
    assert!(
        s.set_runoff_area_field("a1", WIDTH_FIELD, &json!("wide"))
            .is_err()
    );
    assert!(s.set_runoff_area_field("a1", "colour", &json!(1)).is_err());
}

#[test]
fn the_defaults_come_from_the_core() {
    assert_eq!(BAND_DEFAULTS.width_m, DEFAULT_BAND_WIDTH_M);
    assert_eq!(
        (BAND_DEFAULTS.min_m, BAND_DEFAULTS.max_m),
        (MIN_OFFSET_M, MAX_OFFSET_M)
    );
    assert_eq!(BAND_DEFAULTS.spacing_m, BAND_POINT_SPACING_M);
    assert_eq!(BAND_DEFAULTS.step_m, OFFSET_STEP_M);
}

#[test]
fn default_areas_replace_every_area_and_undo_in_one_step() {
    let mut s = stadium();
    s.add_runoff_band_at(
        "grass",
        6.0,
        (
            beside(&s, 100.0, half(&s) + 2.0),
            beside(&s, 220.0, half(&s) + 8.0),
        ),
    )
    .unwrap();
    // The stadium's two hairpins each get a gravel trap and asphalt over it.
    assert_eq!(s.place_default_areas().unwrap(), 4);
    let surfaces: Vec<&str> = s.runoff_views().iter().map(|v| v.surface).collect();
    assert_eq!(surfaces, ["gravel", "asphalt", "gravel", "asphalt"]);
    assert!(s.undo());
    assert_eq!(s.runoff_views().len(), 1);
}

#[test]
fn simplifying_a_band_drops_its_extra_points_and_undoes() {
    let mut s = stadium();
    let from = beside(&s, 100.0, half(&s) + 2.0);
    let to = beside(&s, 400.0, half(&s) + 8.0);
    s.add_runoff_band_at("grass", 6.0, (from, to)).unwrap();
    let before = s.editor().document().runoff_areas()[0].points.len();
    let removed = s.simplify_runoff_area("a1").unwrap();
    assert!(removed > 0);
    assert_eq!(
        s.editor().document().runoff_areas()[0].points.len(),
        before - removed
    );
    assert!(s.undo());
    assert_eq!(s.editor().document().runoff_areas()[0].points.len(), before);
    assert!(s.simplify_runoff_area("zz").is_err());
}
