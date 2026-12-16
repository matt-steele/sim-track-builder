//! Unit tests for the parent module.
use super::*;

#[test]
fn lighting_ini_matches_mugellos_layout() {
    let text = lighting_ini(AcSun {
        pitch_deg: 35,
        heading_deg: 125,
    });
    assert_eq!(
        text,
        "[LIGHTING]\r\nSUN_PITCH_ANGLE=35\r\nSUN_HEADING_ANGLE=125\r\n"
    );
}
