//! Unit tests for the line's public types.

use super::*;

#[test]
fn kinds_have_the_names_saves_use() {
    let kinds = [
        HandleKind::Entry,
        HandleKind::Apex,
        HandleKind::Exit,
        HandleKind::Point,
    ];
    let names: Vec<_> = kinds.iter().map(|k| k.name()).collect();
    assert_eq!(names, ["entry", "apex", "exit", "point"]);
    for kind in kinds {
        assert_eq!(
            serde_json::to_string(&kind).unwrap(),
            format!("\"{}\"", kind.name())
        );
    }
}

#[test]
fn edits_and_added_points_read_and_write_the_web_app_format() {
    // A removal is written only when set; a kind only when given.
    let edit: HandleEdit = serde_json::from_str(r#"{"alongM":1,"offsetM":-2}"#).unwrap();
    assert_eq!(
        edit,
        HandleEdit {
            along_m: 1.0,
            offset_m: -2.0,
            removed: false
        }
    );
    assert_eq!(
        serde_json::to_string(&edit).unwrap(),
        r#"{"alongM":1.0,"offsetM":-2.0}"#
    );
    let point: AddedPoint =
        serde_json::from_str(r#"{"id":"u1","trackS":5,"offsetM":0.5,"kind":"apex"}"#).unwrap();
    assert_eq!(point.kind, Some(HandleKind::Apex));
    let plain = AddedPoint {
        kind: None,
        ..point
    };
    assert!(!serde_json::to_string(&plain).unwrap().contains("kind"));
}
