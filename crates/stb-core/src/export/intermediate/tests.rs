//! Tests for the assembled contract document.

use super::test_support::{TEST_ID, open_road, rich};
use super::*;

#[test]
fn the_document_names_its_schema_and_the_track() {
    let doc = &rich().packet.document;
    assert_eq!(doc["schema"]["name"], SCHEMA_NAME);
    assert_eq!(doc["schema"]["version"], SCHEMA_VERSION);
    assert_eq!(doc["meta"]["trackId"], TEST_ID);
    assert_eq!(doc["meta"]["closed"], true);
    assert_eq!(doc["meta"]["units"], "m");
    let lap = doc["meta"]["lapLengthM"].as_f64().unwrap();
    assert!((lap - rich().built.length_m).abs() < 1e-3);
}

#[test]
fn an_open_road_says_it_is_not_closed() {
    assert_eq!(open_road().packet.document["meta"]["closed"], false);
}

#[test]
fn the_document_has_every_part_of_the_contract() {
    let doc = &rich().packet.document;
    for key in [
        "meta",
        "centreline",
        "elements",
        "kerbs",
        "walls",
        "areas",
        "pitLane",
        "grid",
        "timing",
        "terrain",
        "sky",
        "scenery",
        "structures",
        "decor",
        "physics",
    ] {
        assert!(doc.get(key).is_some(), "{key}");
    }
    // A track without a pit lane leaves that part out.
    assert!(open_road().packet.document.get("pitLane").is_none());
}

#[test]
fn the_physics_part_names_the_kn5_and_lists_its_meshes() {
    let physics = &rich().packet.document["physics"];
    assert_eq!(physics["kn5"], format!("{TEST_ID}.kn5"));
    assert_eq!(physics["meshNamePattern"], PHYSICS_PATTERN);
    assert_eq!(physics["heightToleranceM"], HEIGHT_TOLERANCE_M);
    let meshes = physics["meshes"].as_array().unwrap();
    assert!(meshes.iter().any(|m| m["physics"] == true));
    assert!(meshes.iter().any(|m| m["physics"] == false));
}

#[test]
fn the_height_grid_comes_with_the_document_that_names_it() {
    let packet = &rich().packet;
    let map = &packet.document["terrain"]["heightmap"];
    let bytes = packet
        .heights
        .as_ref()
        .expect("the fixture has imported ground");
    let cells = map["cols"].as_u64().unwrap() * map["rows"].as_u64().unwrap();
    assert_eq!(bytes.len() as u64, cells * 4);
}

#[test]
fn the_document_is_deterministic() {
    // Building the same export twice gives the same text, so a packet can be hashed.
    let b = rich();
    let again = intermediate(&b.editor, &b.built, &b.detail).expect("builds");
    assert_eq!(again, b.packet);
}

#[test]
fn the_document_carries_the_racing_lines_g_loads() {
    let line = &test_support::rich().packet.document["racingLine"];
    assert!(line["count"].as_u64().unwrap() > 100);
    assert!(line["lateralG"].is_array() && line["longitudinalG"].is_array());
}
