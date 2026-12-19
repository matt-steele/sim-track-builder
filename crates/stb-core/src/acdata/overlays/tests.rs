//! Unit tests for `overlays.ini` generation.

use super::*;

#[test]
fn writes_the_count_then_each_checkpoint_in_mugellos_layout() {
    let text = overlays_ini(&[Checkpoint {
        position: Vec3::new(-58.0, 0.5, 25.25),
        forward: Vec3::new(-1.0, 0.0, 0.0),
    }]);
    assert_eq!(
        text,
        "[MAIN]\r\nOVERLAYS_COUNT=1\r\n\r\n[CHECKPOINT_0]\r\nWORLD_POSITION=-58 ,0.5 ,25.25\r\n\
         OFFSET=0 ,3 ,0\r\nWIDTH=15\r\nHEIGHT=1.5\r\nORIENTATION=1 ,0 ,0\r\n"
    );
}

#[test]
fn numbers_checkpoints_in_order() {
    let at = |x: f64| Checkpoint {
        position: Vec3::new(x, 0.0, 0.0),
        forward: Vec3::new(0.0, 0.0, 1.0),
    };
    let text = overlays_ini(&[at(1.0), at(2.0), at(3.0)]);
    assert!(text.contains("OVERLAYS_COUNT=3"));
    let second = text.find("[CHECKPOINT_1]").unwrap();
    assert!(text[second..].starts_with("[CHECKPOINT_1]\r\nWORLD_POSITION=2 ,0 ,0"));
    assert!(text.contains("[CHECKPOINT_2]"));
}

#[test]
fn vectors_are_comma_spaced_like_mugello_without_negative_zero() {
    assert_eq!(vector([0.25, -1.0, -0.0]), "0.25 ,-1 ,0");
}

#[test]
fn rounding_noise_is_written_as_zero() {
    assert_eq!(vector([2.8e-16, -3e-9, 0.5]), "0 ,0 ,0.5");
}
