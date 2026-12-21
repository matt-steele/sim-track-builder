//! Unit tests for the parent module.
use super::*;

/// The scatter pack registry Track Polish reads, as text.
const REGISTRY: &str = include_str!("../../../../blender_plus/assets/packs/scatter_regions.json");

/// A pack's manifest by folder name.
fn manifest(folder: &str) -> serde_json::Value {
    let path = format!(
        "{}/../../blender_plus/assets/packs/{folder}/pack.json",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_str(&std::fs::read_to_string(path).expect("reads")).expect("parses")
}

#[test]
fn a_biome_is_found_by_name_in_any_case() {
    assert_eq!(parse_biome("arid"), Some("arid"));
    assert_eq!(parse_biome("  Temperate "), Some("temperate"));
    assert_eq!(parse_biome("ARID"), Some("arid"));
}

#[test]
fn anything_else_is_not_a_biome() {
    assert_eq!(parse_biome(""), None);
    assert_eq!(parse_biome("forest"), None);
}

#[test]
fn only_a_named_unknown_biome_is_unsupported() {
    assert!(!is_unsupported(AUTO_BIOME));
    assert!(!is_unsupported("arid"));
    assert!(is_unsupported("forest"));
}

#[test]
fn the_notice_names_the_saved_biome() {
    assert!(unsupported_notice("tropical").contains("tropical"));
}

#[test]
fn the_names_match_the_scatter_pack_regions() {
    let registry: serde_json::Value = serde_json::from_str(REGISTRY).expect("reads");
    let mut regions: Vec<String> = registry["packs"]
        .as_array()
        .expect("has packs")
        .iter()
        .map(|p| {
            manifest(p.as_str().expect("name"))["region"]["name"]
                .as_str()
                .expect("region")
                .to_owned()
        })
        .collect();
    regions.sort_unstable();
    let mut ours: Vec<String> = BIOME_NAMES.iter().map(|n| (*n).to_owned()).collect();
    ours.sort_unstable();
    assert_eq!(regions, ours);
}
