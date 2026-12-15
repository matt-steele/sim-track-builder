use super::*;
use crate::checks::DataFiles;
use crate::testing::{Fixture, mentions};

/// One valid camera section.
const CAMERA: &str =
    "[CAMERA_0]\r\nNAME=1\r\nMIN_FOV=20\r\nMAX_FOV=20\r\nIN_POINT=0.1\r\nOUT_POINT=0.4\r\n";

#[test]
fn recognises_camera_set_files() {
    assert!(is_camera_set("data/cameras.ini"));
    assert!(is_camera_set("data/cameras_start.ini"));
    assert!(is_camera_set("data/Cameras_2.INI"));
    assert!(!is_camera_set("data/camera_facing.ini"));
    assert!(!is_camera_set("data/sub/cameras.ini"));
    assert!(!is_camera_set("cameras.ini"));
}

#[test]
fn our_exported_cameras_pass() {
    // Needs the exporter to have written them (Cameras 2/3).
    let fx = Fixture::oval("oval");
    assert!(fx.run(&DataFiles).is_empty());
}

#[test]
fn a_matching_count_and_good_ranges_pass() {
    let fx = Fixture::oval("oval");
    fx.write(
        "data/cameras.ini",
        format!("[HEADER]\r\nCAMERA_COUNT=1\r\n\r\n{CAMERA}"),
    );
    assert!(fx.run(&DataFiles).is_empty());
}

#[test]
fn the_count_must_match_the_sections() {
    let fx = Fixture::oval("oval");
    fx.write(
        "data/cameras.ini",
        format!("[HEADER]\r\nCAMERA_COUNT=3\r\n\r\n{CAMERA}"),
    );
    assert!(mentions(
        &fx.run(&DataFiles),
        "CAMERA_COUNT must equal the 1 [CAMERA_n] sections"
    ));
    fx.write("data/cameras.ini", CAMERA);
    assert!(mentions(&fx.run(&DataFiles), "CAMERA_COUNT must equal"));
}

#[test]
fn bad_zoom_and_ranges_are_errors() {
    let fx = Fixture::oval("oval");
    let bad = "[HEADER]\r\nCAMERA_COUNT=1\r\n\r\n[CAMERA_0]\r\nMIN_FOV=0\r\nMAX_FOV=20\r\nIN_POINT=0.6\r\nOUT_POINT=0.4\r\n";
    fx.write("data/cameras.ini", bad);
    let found = fx.run(&DataFiles);
    assert!(mentions(
        &found,
        "CAMERA_0 MIN_FOV must be a positive number"
    ));
    assert!(mentions(
        &found,
        "CAMERA_0 needs IN_POINT and OUT_POINT from 0 to 1"
    ));
    let past = bad
        .replace("IN_POINT=0.6", "IN_POINT=0.2")
        .replace("OUT_POINT=0.4", "OUT_POINT=1.5");
    fx.write("data/cameras.ini", &past);
    assert!(mentions(
        &fx.run(&DataFiles),
        "needs IN_POINT and OUT_POINT"
    ));
}

#[test]
fn an_unreadable_set_is_left_to_the_ini_check() {
    let fx = Fixture::oval("oval");
    fx.write("data/cameras.ini", "[CAMERA_0]\r\nnot an entry\r\n");
    let found = fx.run(&DataFiles);
    assert!(!mentions(&found, "CAMERA_COUNT"));
}
