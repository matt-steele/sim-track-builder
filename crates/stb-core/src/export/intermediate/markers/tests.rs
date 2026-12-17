//! Tests for the markers and meshes read back from the `.kn5`.

use super::*;
use crate::export::intermediate::test_support::{TEST_ID, rich};

#[test]
fn the_track_kn5_is_read_back_by_its_id() {
    let b = rich();
    let kn5 = read_track_kn5(&b.built).expect("reads");
    assert!(!meshes(&kn5).is_empty());
    // A folder without its kn5 is refused with the file's name.
    let mut broken = clone_built(&b.built);
    broken
        .files
        .files
        .retain(|f| f.path != format!("{TEST_ID}.kn5"));
    let error = read_track_kn5(&broken).unwrap_err().to_string();
    assert!(error.contains("kn5"), "{error}");
}

/// A copy of `built` to take a file out of.
fn clone_built(built: &crate::editor::BuiltTrack) -> crate::editor::BuiltTrack {
    crate::editor::BuiltTrack {
        files: built.files.clone(),
        length_m: built.length_m,
        markers: built.markers,
        has_pit_lane: built.has_pit_lane,
        wanted: built.wanted,
        grid: built.grid,
    }
}

#[test]
fn the_grid_lists_its_slots_in_order_and_the_hotlap_start() {
    let kn5 = read_track_kn5(&rich().built).unwrap();
    let g = grid(&kn5);
    let slots = g["slots"].as_array().unwrap();
    assert_eq!(slots.len(), rich().built.markers.grid_slots);
    assert_eq!(slots[0]["name"], "AC_START_0");
    assert_eq!(slots[1]["name"], "AC_START_1");
    assert_eq!(g["hotlapStart"]["name"], HOTLAP_NAME);
}

#[test]
fn pit_boxes_come_in_box_order() {
    let kn5 = read_track_kn5(&rich().built).unwrap();
    let boxes = pit_boxes(&kn5);
    assert_eq!(boxes.len(), rich().built.markers.pit_boxes);
    assert!(boxes.len() > 1);
    assert_eq!(boxes[0]["name"], "AC_PIT_0");
}

#[test]
fn timing_gates_start_at_the_start_line_and_sector_lines_are_named() {
    let kn5 = read_track_kn5(&rich().built).unwrap();
    let ids: Vec<String> = ["sa".to_owned(), "sb".to_owned()].to_vec();
    let t = timing(&kn5, &ids);
    let gates = t["gates"].as_array().unwrap();
    assert!(gates.len() >= 2);
    assert_eq!(gates[0]["index"], 0);
    assert!(gates[0].get("id").is_none());
    assert_eq!(gates[1]["id"], "sa");
    assert_eq!(gates[1]["left"].as_array().unwrap().len(), 3);
}

#[test]
fn physics_names_are_digits_then_capitals() {
    for name in ["01ROAD1", "01KERB235", "1ROAD", "12-WALL", "01WALL1"] {
        assert!(is_physics_name(name), "{name}");
    }
    for name in [
        "TREES_1",
        "MARKS1",
        "AC_START_0",
        "01",
        "01road",
        "",
        "-01ROAD",
    ] {
        assert!(!is_physics_name(name), "{name}");
    }
}

#[test]
fn meshes_say_which_are_physics() {
    let kn5 = read_track_kn5(&rich().built).unwrap();
    let list = meshes(&kn5);
    let road = list
        .iter()
        .find(|m| m["name"].as_str().unwrap().contains("ROAD"))
        .unwrap();
    assert_eq!(road["physics"], true);
    assert!(road["vertices"].as_u64().unwrap() > 0);
    // The painted pit markings are visual only.
    assert!(
        list.iter()
            .any(|m| m["name"].as_str().unwrap().starts_with("MARKS") && m["physics"] == false)
    );
}
