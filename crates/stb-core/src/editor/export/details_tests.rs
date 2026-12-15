//! Unit tests for the track details in the export (B-09), kept apart from `tests.rs` for its size limit.

use super::tests::stadium_editor;
use crate::export::ExportSpec;

#[test]
fn the_track_details_reach_ui_track_json() {
    let mut editor = stadium_editor();
    for (name, text) in [
        ("displayName", "Stadium GP"),
        ("country", "Italy"),
        ("city", "Scarperia"),
        ("description", "Two straights"),
        ("tags", "circuit, original"),
        ("author", "Matt"),
        ("version", "1.0"),
    ] {
        editor.set_detail(name, text, 1).unwrap();
    }
    let built = editor.build_export(&ExportSpec::new("stb_test")).unwrap();
    let ui: serde_json::Value =
        serde_json::from_slice(built.files.get("ui/ui_track.json").unwrap()).unwrap();
    assert_eq!(ui["name"], "Stadium GP");
    assert_eq!(ui["country"], "Italy");
    assert_eq!(ui["city"], "Scarperia");
    assert_eq!(ui["description"], "Two straights");
    assert_eq!(ui["tags"], serde_json::json!(["circuit", "original"]));
    assert_eq!(ui["author"], "Matt");
    assert_eq!(ui["version"], "1.0");
}

#[test]
fn an_untouched_track_keeps_the_default_details_and_the_files_name() {
    let editor = stadium_editor();
    let mut spec = ExportSpec::new("stb_test");
    spec.display_name = "File name".to_owned();
    let built = editor.build_export(&spec).unwrap();
    let ui: serde_json::Value =
        serde_json::from_slice(built.files.get("ui/ui_track.json").unwrap()).unwrap();
    assert_eq!(ui["name"], "File name");
    assert_eq!(ui["country"], "Unknown");
    assert_eq!(ui["tags"], serde_json::json!(["circuit"]));
    assert!(ui.get("author").is_none() && ui.get("version").is_none());
}
