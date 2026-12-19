//! Unit tests for the session's camera paths.

use super::*;

#[test]
fn a_track_without_a_pit_lane_offers_the_racing_line() {
    let s = Session::default();
    assert_eq!(s.camera_path_kinds(), vec![("race", "Racing line")]);
}

#[test]
fn the_racing_line_path_is_the_racing_lines_length() {
    let s = Session::default();
    let path = s.camera_path("race").expect("a path");
    assert!((path.length_m() - s.editor().racing_line().length_m).abs() < 1e-9);
}

#[test]
fn unknown_ids_and_missing_routes_give_no_path() {
    let s = Session::default();
    assert!(s.camera_path("nope").is_none());
    assert!(s.camera_path("pit").is_none());
}

#[test]
fn the_eyes_start_at_the_cores_height() {
    assert!((Session::drive_eye_height() - DRIVER_EYE_HEIGHT_M).abs() < f64::EPSILON);
}
