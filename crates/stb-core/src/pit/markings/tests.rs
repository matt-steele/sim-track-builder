//! Unit tests for the pit lane markings' settings.
use super::*;

#[test]
fn the_default_paints_nothing_and_a_new_lane_paints_everything() {
    let none = PitMarkings::default();
    assert!(!none.is_painted() && !none.has_box_outlines());
    let new = PitMarkings::standard();
    assert!(new.is_painted() && new.has_box_outlines());
    assert_eq!(new.line_width_m, DEFAULT_LINE_WIDTH_M);
    assert_eq!(new.hot_lane_m, DEFAULT_HOT_LANE_M);
}

#[test]
fn a_zero_box_size_leaves_the_outlines_out() {
    let mut m = PitMarkings::standard();
    m.box_length_m = 0.0;
    assert!(m.is_painted() && !m.has_box_outlines());
    m.box_length_m = 6.0;
    m.box_width_m = 0.0;
    assert!(!m.has_box_outlines());
}

#[test]
fn a_file_without_markings_or_with_some_missing_gets_the_defaults() {
    // Saved as camelCase; a missing field takes its default, so old files paint nothing.
    let value = serde_json::json!({ "lineWidthM": 0.2, "hotLaneM": 5.0 });
    let back: PitMarkings = serde_json::from_value(value).unwrap();
    assert_eq!((back.line_width_m, back.hot_lane_m), (0.2, 5.0));
    assert_eq!(back.secondary_lane_m, DEFAULT_SECONDARY_LANE_M);
    let none: PitMarkings = serde_json::from_value(serde_json::json!({})).unwrap();
    assert_eq!(none, PitMarkings::default());
}
