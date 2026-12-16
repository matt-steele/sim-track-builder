//! Unit tests for the session's driver's-eye camera.

use super::*;

#[test]
fn the_camera_travels_the_racing_line() {
    let s = Session::default();
    assert!(s.drive_length() > 100.0);
    assert_eq!(s.drive_length(), s.editor().racing_line().length_m);
}

#[test]
fn the_pose_sits_above_the_road_at_the_asked_height() {
    let s = Session::default();
    let low = s.drive_pose(10.0, 1.0).expect("a pose");
    let high = s.drive_pose(10.0, 2.0).expect("a pose");
    assert!(((high.eye - low.eye).length() - 1.0).abs() < 1e-9);
    assert!((Session::drive_eye_height() - DRIVER_EYE_HEIGHT_M).abs() < f64::EPSILON);
}
