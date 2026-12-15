//! Unit tests for the pit lane and start line warning.

use crate::session::tests::stadium;
use serde_json::json;

#[test]
fn no_warning_without_a_pit_lane_or_a_chosen_start() {
    let mut s = stadium();
    assert_eq!(s.pit_start_warning(), None);
    s.add_pit_lane(0).unwrap();
    assert_eq!(s.pit_start_warning(), None, "automatic start");
    assert!(s.move_pit_to_start().is_err());
}

/// The stadium with 1 km straights, a pit lane on the first and the start on the second.
fn long_stadium() -> crate::session::Session {
    let mut s = stadium();
    s.set_field(0, "lengthM", json!(1000.0)).unwrap();
    s.set_field(2, "lengthM", json!(1000.0)).unwrap();
    s.add_pit_lane(0).unwrap();
    s.set_start_element(Some(2)).unwrap();
    s
}

#[test]
fn a_far_start_warns_with_the_distance_and_moving_the_lane_clears_it() {
    let mut s = long_stadium();
    let text = s.pit_start_warning().expect("far");
    assert!(text.starts_with("Pit lane is ") && text.ends_with(" m from the start line."));
    s.move_pit_to_start().unwrap();
    assert_eq!(s.pit_start_warning(), None);
    assert!(s.undo());
    assert!(s.pit_start_warning().is_some());
}

#[test]
fn a_near_start_does_not_warn() {
    let mut s = long_stadium();
    s.set_start_element(Some(0)).unwrap();
    assert_eq!(s.pit_start_warning(), None);
}
