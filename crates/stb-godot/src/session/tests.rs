//! Unit tests for the editing session, and a closed layout the other session tests share.

use super::*;
use serde_json::json;

/// A closed stadium: two 300 m straights joined by two left 180° corners.
pub(crate) fn stadium() -> Session {
    let mut s = Session::default();
    // Start from straight, corner, straight; make the corner a left 180° and add the other half.
    s.set_field(0, "lengthM", json!(300.0)).expect("length");
    s.set_field(1, "direction", json!("left")).expect("left");
    s.set_field(1, "turnDeg", json!(180.0)).expect("degrees");
    s.set_field(2, "lengthM", json!(300.0)).expect("length");
    s.append("corner").expect("corner");
    s.set_field(3, "direction", json!("left")).expect("left");
    s.set_field(3, "turnDeg", json!(180.0)).expect("degrees");
    s.set_closed(true).expect("close");
    assert!(s.editor().layout().closed, "the stadium closes");
    s
}

#[test]
fn starts_with_three_elements_and_lists_kinds() {
    let s = Session::default();
    assert_eq!(s.element_count(), 3);
    assert_eq!(Session::kind_names(), ["straight", "corner"]);
    // A chicane is no element kind any more (U-37).
    assert_eq!(s.kind_name(0), Some("straight"));
    assert_eq!(s.kind_name(1), Some("corner"));
    assert_eq!(s.kind_name(9), None);
}

#[test]
fn edits_forward_to_the_editor() {
    let mut s = Session::default();
    s.append("corner").expect("append");
    assert!(s.append("chicane").is_err());
    s.prepend("corner").expect("prepend");
    s.insert("straight", 2).expect("insert");
    assert_eq!(s.element_count(), 6);
    assert_eq!(s.editor().selected(), Some(2));
    s.change_kind(2, "corner").expect("kind");
    s.remove(0).expect("remove");
    s.set_all_widths(12.0).expect("widths");
    s.rotate_to_deg(90.0).expect("rotate");
    assert!(s.undo() && s.redo());
    s.select(None).expect("clear");
    assert_eq!(s.editor().selected(), None);
}

#[test]
fn bad_input_is_reported_as_text() {
    let mut s = Session::default();
    assert!(s.append("hairpin").unwrap_err().contains("hairpin"));
    assert!(s.prepend("x").is_err() && s.insert("x", 1).is_err());
    assert!(s.change_kind(0, "x").is_err());
    assert!(s.remove(7).is_err());
    assert!(s.set_field(0, "wings", json!(1)).is_err());
    assert!(s.select(Some(7)).is_err());
    assert!(s.set_all_widths(f64::NAN).is_err());
    assert!(s.rotate_to_deg(f64::NAN).is_err());
    assert!(s.set_closed(true).is_ok());
}

#[test]
fn fields_and_auto_length_follow_the_element() {
    let mut s = Session::default();
    assert_eq!(s.fields(0).len(), 2);
    assert_eq!(s.fields(1).len(), 7);
    assert!(s.fields(9).is_empty());
    assert!(s.length_is_auto(0) && s.length_is_auto(9));
    s.set_field(0, "lengthM", json!(40.0)).expect("set");
    assert!(!s.length_is_auto(0));
    assert!(!s.undo() || s.length_is_auto(0));
}

#[test]
fn the_stadium_helper_closes() {
    let s = stadium();
    assert!(s.loop_state().closed);
}

#[test]
fn layout_fields_set_widths_and_rotation() {
    let mut s = Session::default();
    let names: Vec<&str> = s.layout_fields().iter().map(|f| f.name).collect();
    s.set_layout_field(names[0], &json!(11.0)).expect("widths");
    assert_eq!(s.layout_fields()[0].value, 11.0);
    s.set_layout_field(names[1], &json!(45)).expect("rotation");
    assert!((s.rotation_deg() - 45.0).abs() < 1e-9);
    assert!(s.set_layout_field(names[1], &json!("a")).is_err());
    assert!(s.set_layout_field("tilt", &json!(1)).is_err());
}
