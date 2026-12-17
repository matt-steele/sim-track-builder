//! Unit tests for opening and saving files.

use super::*;
use crate::editor::element::ElementKind;

/// A small web app file with a racing line edit and an embedded image.
const WEB_FILE: &str = r#"{
  "format": "stb-file", "version": 1, "kind": "track", "name": "Test", "description": "d",
  "createdAt": "2026-01-01T00:00:00.000Z",
  "scenario": {
    "format": "stb-track", "version": 2,
    "track": { "elements": [
      { "id": "a1", "kind": "straight", "widthM": 8, "lengthM": 60 },
      { "id": "a2", "kind": "corner", "widthM": 8, "direction": "right", "tightness": 0.5,
        "turnDeg": 90, "radiusChange": 0, "widthChange": 0, "apexType": "single" }
    ] },
    "lineEdits": { "a2": { "apex": 0.3 } }
  },
  "assets": { "img": { "dataUrl": "data:image/png;base64,AA==" } }
}"#;

#[test]
fn web_files_open_with_their_ids_and_extras() {
    let doc = open_file(WEB_FILE).expect("opens");
    assert_eq!(doc.ids(), ["a1", "a2"]);
    assert_eq!(doc.meta().name, "Test");
    assert_eq!(doc.meta().description.as_deref(), Some("d"));
    assert!(doc.meta().scenario_extras.contains_key("lineEdits"));
    assert!(doc.meta().assets.is_some());
}

#[test]
fn saving_and_reopening_keeps_everything() {
    let mut doc = open_file(WEB_FILE).expect("opens");
    doc.append(ElementKind::Corner).expect("add");
    let saved = doc.to_file_text("", "2026-12-15T00:00:00Z");
    let again = open_file(&saved).expect("reopens");
    assert_eq!(again.track(), doc.track());
    assert_eq!(again.ids(), doc.ids());
    assert_eq!(again.meta(), doc.meta());
    // The envelope matches what the web app writes.
    let value: Value = serde_json::from_str(&saved).expect("json");
    assert_eq!(value["format"], "stb-file");
    assert_eq!(value["kind"], "track");
    assert_eq!(value["createdAt"], "2026-01-01T00:00:00.000Z");
    assert_eq!(value["scenario"]["version"], 2);
    assert_eq!(value["scenario"]["track"]["elements"][0]["id"], "a1");
}

#[test]
fn a_new_document_gets_a_name_and_time() {
    let doc = Document::default();
    let value: Value = serde_json::from_str(&doc.to_file_text("  ", "NOW")).expect("json");
    assert_eq!(value["name"], UNNAMED);
    assert_eq!(value["createdAt"], "NOW");
    assert!(value.get("description").is_none() && value.get("assets").is_none());
    let named: Value = serde_json::from_str(&doc.to_file_text("Mine", "NOW")).expect("json");
    assert_eq!(named["name"], "Mine");
}

#[test]
fn bare_saves_open_too() {
    let save = r#"{"format":"stb-track","version":1,"track":{"elements":[
      {"id":"e1","kind":"straight","widthM":8},{"id":"e2","kind":"straight","widthM":8}]}}"#;
    let doc = open_file(save).expect("opens");
    assert_eq!(doc.ids(), ["e1", "e2"]);
    assert!(doc.meta().name.is_empty() && doc.meta().scenario_extras.is_empty());
}

#[test]
fn bad_files_are_refused_with_a_reason() {
    let error = open_file("not json").expect_err("refused");
    assert!(error.to_string().contains("not a valid track file"));
    assert!(open_file(r#"{"format":"other"}"#).is_err());
}

#[test]
fn ids_and_texts_are_read_defensively() {
    assert!(element_ids(&json!({})).is_empty());
    assert_eq!(
        element_ids(&json!({"track":{"elements":[{"kind":"x"}]}})),
        [""]
    );
    assert_eq!(text(&json!({"a": 1}), "a"), None);
}

#[test]
fn saved_numbers_reopen_bit_for_bit() {
    // Held-still edits leave arbitrary start poses; a save must not round them.
    let mut doc = Document::default();
    doc.track.start = Some(crate::layout::Pose {
        x: -83.407_027_619_549_08,
        y: 105.086_327_040_871_24,
        heading: -0.810_588_701_160_560_9,
    });
    let text = doc.to_file_text("Exact", "2026-12-15T00:00:00Z");
    let reopened = open_file(&text).expect("opens");
    assert_eq!(reopened.track().start, doc.track().start);
}

#[test]
fn take_land_reads_the_relief_and_leaves_bad_fields_as_extras() {
    // A good relief is taken out of the extras; bad terrain points stay as extras.
    let mut doc = open_file(WEB_FILE).unwrap();
    let extras = &mut doc.meta.scenario_extras;
    extras.insert(
        super::super::RELIEF_FIELD.to_owned(),
        serde_json::json!({"seed": 3, "heightM": 10.0, "featureM": 200.0, "roughness": 0.4}),
    );
    extras.insert(
        super::super::TERRAIN_FIELD.to_owned(),
        serde_json::json!("bad"),
    );
    take_land(&mut doc);
    assert_eq!(doc.relief().map(|r| r.seed), Some(3));
    assert!(doc.terrain_points().is_empty());
    assert!(
        doc.meta
            .scenario_extras
            .contains_key(super::super::TERRAIN_FIELD)
    );
    assert!(
        !doc.meta
            .scenario_extras
            .contains_key(super::super::RELIEF_FIELD)
    );
}

#[test]
fn a_file_with_an_out_of_range_width_opens_with_the_width_clamped() {
    let doc = Document::default();
    let text = doc
        .to_file_text("w", "2026-01-01T00:00:00Z")
        .replace("\"widthM\":8.0", "\"widthM\":1000000000.0");
    assert!(
        text.contains("1000000000"),
        "the test file holds the wide road"
    );
    let opened = open_file(&text).expect("opens");
    assert!(
        opened
            .track()
            .elements
            .iter()
            .all(|e| e.width_m() <= crate::layout::MAX_WIDTH_M)
    );
}

#[test]
fn take_placed_things_leaves_unreadable_fields_as_extras() {
    // A kerbs field that does not read stays in the extras, so saving writes it back.
    let mut doc = Document::default();
    doc.meta
        .scenario_extras
        .insert(crate::editor::KERBS_FIELD.to_owned(), json!("junk"));
    take_placed_things(&mut doc);
    assert!(doc.kerbs.is_empty());
    assert!(
        doc.meta
            .scenario_extras
            .contains_key(crate::editor::KERBS_FIELD)
    );
}
