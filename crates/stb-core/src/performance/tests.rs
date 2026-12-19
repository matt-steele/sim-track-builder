//! Unit tests for the parent module.
use super::*;

/// The preset file Track Polish reads, as text.
const PRESET_FILE: &str = include_str!("../../../../blender_plus/presets/presets.json");

#[test]
fn a_preset_is_found_by_name_in_any_case() {
    assert_eq!(parse_preset("low"), Some("low"));
    assert_eq!(parse_preset("  Medium "), Some("medium"));
    assert_eq!(parse_preset("HIGH"), Some("high"));
}

#[test]
fn anything_else_is_not_a_preset() {
    assert_eq!(parse_preset(""), None);
    assert_eq!(parse_preset("ultra"), None);
}

#[test]
fn the_names_and_default_match_the_preset_file() {
    let file: serde_json::Value = serde_json::from_str(PRESET_FILE).expect("reads");
    let mut names: Vec<&str> = file["presets"]
        .as_object()
        .expect("has presets")
        .keys()
        .map(String::as_str)
        .collect();
    names.sort_unstable();
    let mut ours = PRESET_NAMES.to_vec();
    ours.sort_unstable();
    assert_eq!(names, ours);
    assert_eq!(file["default"], DEFAULT_PRESET);
}
