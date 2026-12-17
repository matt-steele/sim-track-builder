//! Unit tests for the parent module.
use serde_json::json;

use super::*;

#[test]
fn the_fields_show_the_bridge_and_a_change_is_one_undo_step() {
    let mut session = Session::default();
    assert_eq!(session.road_bridge_fields().len(), 5);
    session
        .set_road_bridge_field("pierSpacingM", &json!(10.0))
        .unwrap();
    assert!((session.road_bridge().pier_spacing_m - 10.0).abs() < 1e-9);
    assert_eq!(session.road_bridge_fields()[3].value, json!(10.0));
    assert!(session.editor.undo());
    assert_eq!(session.road_bridge(), Bridge::default());
}

#[test]
fn a_bad_name_or_value_is_refused_with_a_reason() {
    let mut session = Session::default();
    assert!(
        session
            .set_road_bridge_field("pierWidthM", &json!("wide"))
            .is_err()
    );
    assert!(
        session
            .set_road_bridge_field("colour", &json!(1.0))
            .is_err()
    );
    assert!(
        session
            .set_road_bridge_field("abutmentM", &json!(500.0))
            .is_err()
    );
}
