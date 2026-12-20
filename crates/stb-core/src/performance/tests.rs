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

#[test]
fn an_override_is_set_read_cleared_and_range_checked() {
    let mut set = PerformanceOverrides::default();
    assert!(set.is_empty());
    set.set("maxTriangles", " 500000 ").unwrap();
    assert_eq!(set.get("maxTriangles").unwrap(), "500000");
    assert_eq!(set.get("maxDrawCalls").unwrap(), "");
    assert!(!set.is_empty());
    // A bad number or one out of range changes nothing.
    for text in ["many", "-1", "5", "99999999999"] {
        assert!(matches!(
            set.set("maxTriangles", text),
            Err(OverrideError::OutOfRange(..))
        ));
    }
    assert_eq!(set.get("maxTriangles").unwrap(), "500000");
    // Empty clears.
    set.set("maxTriangles", "").unwrap();
    assert!(set.is_empty());
}

#[test]
fn an_unknown_override_is_refused_by_name() {
    let mut set = PerformanceOverrides::default();
    let error = set.set("carScale", "100").unwrap_err();
    assert_eq!(error, OverrideError::Unknown("carScale".into()));
    assert!(error.to_string().contains("carScale"));
    assert!(set.get("carScale").is_err());
    assert!(override_field("lodScalePct").is_some());
}

#[test]
fn an_out_of_range_message_names_the_range() {
    let message = OverrideError::OutOfRange("LOD scale (%)", 25, 400).to_string();
    assert!(message.contains("LOD scale") && message.contains("25") && message.contains("400"));
}

#[test]
fn the_override_names_are_the_ones_the_blender_stage_reads() {
    let names: Vec<&str> = OVERRIDE_FIELDS.iter().map(|f| f.name).collect();
    assert_eq!(
        names,
        [
            "maxTriangles",
            "maxDrawCalls",
            "maxMaterials",
            "scatterDensityPct",
            "lodScalePct"
        ]
    );
    assert!(OVERRIDE_FIELDS.iter().all(|f| f.min < f.max));
}
