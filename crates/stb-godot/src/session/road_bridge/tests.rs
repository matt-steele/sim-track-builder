//! Unit tests for the parent module.
use serde_json::json;

use super::*;

#[test]
fn the_fields_show_the_bridge_and_a_change_is_one_undo_step() {
    let mut session = Session::default();
    assert_eq!(session.road_bridge_fields().len(), 8);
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

#[test]
fn the_tunnel_settings_follow_the_bridge_ones_and_set_through_the_same_call() {
    let mut session = Session::default();
    let fields = session.road_bridge_fields();
    assert_eq!(fields[5].name, "tunnelWallM");
    session
        .set_road_bridge_field("tunnelWallM", &json!(0.6))
        .unwrap();
    assert!(session.road_tunnel().is_built());
    assert_eq!(session.road_bridge_fields()[5].value, json!(0.6));
    assert!(session.editor.undo());
    assert_eq!(session.road_tunnel(), Tunnel::default());
}
