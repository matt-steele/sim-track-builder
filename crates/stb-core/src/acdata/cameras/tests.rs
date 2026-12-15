//! Unit tests for `cameras.ini` generation.

use super::*;

/// A camera looking along +X from 5 m up.
fn camera() -> CameraView {
    CameraView {
        name: "1".to_owned(),
        position: Vec3::new(1.5, 5.0, -2.0),
        forward: Vec3::new(1.0, 0.0, 0.0),
        up: Vec3::new(0.0, 1.0, 0.0),
        fov_deg: 20.0,
        in_point: 0.25,
        out_point: 0.5,
    }
}

#[test]
fn writes_the_header_and_each_camera_in_mugellos_layout() {
    let text = cameras_ini("Tv 1", &[camera()]).unwrap();
    assert!(text.starts_with("[HEADER]\r\nVERSION=3\r\nCAMERA_COUNT=1\r\nSET_NAME=Tv 1\r\n\r\n"));
    assert!(text.contains("[CAMERA_0]\r\nNAME=1\r\nPOSITION=1.5 ,5 ,-2\r\nFORWARD=1 ,0 ,0\r\n"));
    assert!(text.contains("MIN_FOV=20\r\nMAX_FOV=20\r\nIN_POINT=0.25\r\nOUT_POINT=0.5\r\n"));
    assert!(text.contains("SHADOW_SPLIT0=1.8\r\nSHADOW_SPLIT1=20\r\nSHADOW_SPLIT2=180\r\n"));
    assert!(text.contains("SPLINE=\r\n"));
    assert!(text.ends_with("IS_FIXED=1\r\n"));
}

#[test]
fn numbers_each_camera_and_counts_them() {
    let text = cameras_ini("Set", &[camera(), camera(), camera()]).unwrap();
    assert!(text.contains("CAMERA_COUNT=3"));
    for n in 0..3 {
        assert!(text.contains(&format!("[CAMERA_{n}]")));
    }
    assert!(!text.contains("[CAMERA_3]"));
}

#[test]
fn an_empty_set_is_just_a_header() {
    let text = cameras_ini("Empty", &[]).unwrap();
    assert_eq!(
        text,
        "[HEADER]\r\nVERSION=3\r\nCAMERA_COUNT=0\r\nSET_NAME=Empty\r\n"
    );
}

#[test]
fn refuses_nonsense_cameras() {
    let bad_position = CameraView {
        position: Vec3::new(f64::NAN, 0.0, 0.0),
        ..camera()
    };
    let bad_zoom = CameraView {
        fov_deg: 0.0,
        ..camera()
    };
    let reversed = CameraView {
        in_point: 0.6,
        ..camera()
    };
    let past_lap = CameraView {
        out_point: 1.2,
        ..camera()
    };
    for bad in [bad_position, bad_zoom, reversed, past_lap] {
        assert!(cameras_ini("x", &[bad]).is_err());
    }
}

#[test]
fn names_the_first_bad_camera_value() {
    let bad = CameraView {
        in_point: -0.1,
        ..camera()
    };
    assert_eq!(
        cameras_ini("x", &[bad]),
        Err(DataError::BadNumber("camera in and out points"))
    );
}
