//! Tests for the terrain, sky, details and pit lane.

use super::*;
use crate::export::intermediate::test_support::{open_road, rich};

#[test]
fn imported_ground_gives_a_height_grid_and_its_float32_bytes() {
    let b = rich();
    let (terrain, bytes) = terrain(&b.editor);
    // Step 1: the grid's description matches the imported ground.
    let g = b
        .editor
        .document()
        .imported_ground()
        .expect("the fixture imports ground");
    let map = &terrain["heightmap"];
    assert_eq!(map["file"], HEIGHTMAP_FILE);
    assert_eq!(map["format"], HEIGHTMAP_FORMAT);
    assert_eq!(map["cols"], g.grid.cols);
    assert_eq!(map["rows"], g.grid.rows);
    // Step 2: four bytes for every node, and the first is the south-west node's height.
    let bytes = bytes.expect("bytes");
    assert_eq!(bytes.len(), g.grid.cols * g.grid.rows * 4);
    let first = f32::from_le_bytes(bytes[0..4].try_into().unwrap());
    let expected = g.grid.low_m + f64::from(g.grid.levels[0]) * g.grid.step_m - g.datum_m;
    assert!((f64::from(first) - expected).abs() < 1e-3);
    assert_eq!(terrain["source"]["kind"], "imported");
}

#[test]
fn a_track_without_imported_ground_has_no_height_grid() {
    let b = open_road();
    let (terrain, bytes) = terrain(&b.editor);
    assert!(bytes.is_none());
    assert!(terrain.get("heightmap").is_none());
    assert!(["relief", "none"].contains(&terrain["source"]["kind"].as_str().unwrap()));
    assert!(terrain["points"].is_array() && terrain["curves"].is_array());
}

#[test]
fn terrain_points_and_curves_keep_their_ids_and_heights() {
    let b = rich();
    let (terrain, _) = terrain(&b.editor);
    let doc = b.editor.document();
    let points = terrain["points"].as_array().unwrap();
    assert_eq!(points.len(), doc.terrain_points().len());
    let curves = terrain["curves"].as_array().unwrap();
    assert_eq!(curves.len(), doc.terrain_curves().len());
    assert!(!curves.is_empty());
    assert_eq!(curves[0]["id"], doc.terrain_curves()[0].id.as_str());
    assert!(curves[0]["points"].as_array().unwrap()[0]["heightM"].is_number());
}

#[test]
fn generated_relief_is_described_when_there_is_some() {
    let b = rich();
    let relief = b.editor.document().relief();
    let (terrain, _) = terrain(&b.editor);
    assert_eq!(terrain.get("relief").is_some(), relief.is_some());
}

#[test]
fn the_sky_has_its_light_settings_but_no_image_settings() {
    let b = rich();
    let sky = sky(&b.editor);
    for key in ["weather", "cloudCover", "haze", "timeH", "date"] {
        assert!(sky.get(key).is_some(), "{key}");
    }
    assert!(sky.get("hdri").is_none());
    // A place that is not set is left out, not written as null.
    let none = super::sky(&open_road().editor);
    assert!(
        none.get("location")
            .is_none_or(serde_json::Value::is_object)
    );
}

#[test]
fn details_are_the_picker_fields_only() {
    let d = details(&rich().editor);
    let keys: Vec<&String> = d.as_object().unwrap().keys().collect();
    let own = ["performancePreset", "performanceOverrides", "biome"];
    assert!(
        keys.iter()
            .all(|k| DETAIL_FIELDS.contains(&k.as_str()) || own.contains(&k.as_str()))
    );
    assert!(d.get("author").is_some());
}

#[test]
fn the_performance_choice_goes_to_the_blender_stage() {
    // An owned editor of the rich track, since the shared one cannot be edited.
    let mut editor = crate::editor::Editor::default();
    let file = crate::editor::open_file(include_str!(
        "../../../../../stb-validate/tests/fixtures/cholla-pit-circuit.stbtrack"
    ))
    .expect("fixture reads");
    editor.open(file, 0).expect("fixture opens");
    // Nothing chosen: the default preset, and no overrides key.
    let plain = details(&editor);
    assert_eq!(plain["performancePreset"], "high");
    assert!(plain.get("performanceOverrides").is_none());
    // A preset and an override are carried by name.
    editor.set_detail("performancePreset", "low", 0).unwrap();
    editor.set_detail("maxDrawCalls", "700", 0).unwrap();
    let chosen = details(&editor);
    assert_eq!(chosen["performancePreset"], "low");
    assert_eq!(chosen["performanceOverrides"]["maxDrawCalls"], 700);
}

#[test]
fn the_biome_goes_to_the_blender_stage_only_when_picked() {
    let mut editor = crate::editor::Editor::default();
    let file = crate::editor::open_file(include_str!(
        "../../../../../stb-validate/tests/fixtures/cholla-pit-circuit.stbtrack"
    ))
    .expect("fixture reads");
    editor.open(file, 0).expect("fixture opens");
    // Auto: no key, so the stage infers the pack as before.
    assert!(details(&editor).get("biome").is_none());
    editor.set_detail("biome", "arid", 0).unwrap();
    assert_eq!(details(&editor)["biome"], "arid");
}

#[test]
fn the_pit_lane_has_its_road_limit_and_boxes() {
    let b = rich();
    let boxes = vec![serde_json::json!({"name": "AC_PIT_0"})];
    let pit = pit_lane(&b.editor, &b.detail, &boxes).expect("the fixture has a pit lane");
    assert!(pit["path"].as_array().unwrap().len() >= 2);
    assert!(pit["widthM"].as_f64().unwrap() > 0.0);
    assert!(pit["speedLimitKmh"].as_f64().unwrap() > 0.0);
    assert_eq!(pit["boxes"].as_array().unwrap().len(), 1);
    // A track without one has none.
    let o = open_road();
    assert!(pit_lane(&o.editor, &o.detail, &[]).is_none());
}

#[test]
fn look_settings_come_from_the_track_file_extras_only_when_an_object() {
    // A track without look settings has none to pass on.
    assert!(look(&rich().editor).is_none());
    // One with an object passes it through; any other value is ignored.
    let mut editor = crate::editor::Editor::default();
    let text = include_str!("../../../../../../presets/tracks/03-medium-90.stbtrack");
    let mut save: serde_json::Value = serde_json::from_str(text).unwrap();
    save["scenario"]["look"] = json!({"post": {"tonemap": "agx"}});
    let doc = crate::editor::open_file(&save.to_string()).unwrap();
    editor.open(doc, 0).unwrap();
    assert_eq!(look(&editor), Some(json!({"post": {"tonemap": "agx"}})));
    save["scenario"]["look"] = json!("not an object");
    editor
        .open(crate::editor::open_file(&save.to_string()).unwrap(), 0)
        .unwrap();
    assert!(look(&editor).is_none());
}

#[test]
fn ground_look_settings_come_from_the_track_file_extras_only_when_an_object() {
    // A track without colour-patch settings has none to pass on.
    assert!(ground_look(&rich().editor).is_none());
    // One with an object passes it through; any other value is ignored.
    let mut editor = crate::editor::Editor::default();
    let text = include_str!("../../../../../../presets/tracks/03-medium-90.stbtrack");
    let mut save: serde_json::Value = serde_json::from_str(text).unwrap();
    save["scenario"]["groundLook"] = json!({"seed": 11});
    let doc = crate::editor::open_file(&save.to_string()).unwrap();
    editor.open(doc, 0).unwrap();
    assert_eq!(ground_look(&editor), Some(json!({"seed": 11})));
    save["scenario"]["groundLook"] = json!(3);
    editor
        .open(crate::editor::open_file(&save.to_string()).unwrap(), 0)
        .unwrap();
    assert!(ground_look(&editor).is_none());
}
