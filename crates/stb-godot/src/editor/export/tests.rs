//! Unit tests for exporting from the editor.

use super::*;
use stb_core::layout::{TrackSpec, build_layout, parse_track_file};

/// A closed square with 250 m straights, room for the grid and pits.
fn circuit() -> Layout {
    let corner = r#"{"kind":"corner","widthM":10,"direction":"right","tightness":0.5,"turnDeg":90,"radiusChange":0,"widthChange":0,"apexType":"single"}"#;
    let straight = r#"{"kind":"straight","widthM":10,"lengthM":250}"#;
    let elements = [straight, corner].repeat(4).join(",");
    let text = format!(
        r#"{{"format":"stb-track","version":2,"track":{{"closed":true,"elements":[{elements}]}}}}"#
    );
    build_layout(&parse_track_file(&text).unwrap()).unwrap()
}

#[test]
fn writes_a_closed_layout() {
    let dir = tempfile::tempdir().unwrap();
    let folder = export_layout(&circuit(), dir.path(), "square").unwrap();
    assert!(Path::new(&folder).join("square.kn5").is_file());
    // A bad id fails while building.
    assert!(export_layout(&circuit(), dir.path(), "bad id!").is_err());
}

#[test]
fn explains_what_is_missing() {
    let dir = tempfile::tempdir().unwrap();
    assert!(export_layout(&circuit(), Path::new(""), "x").is_err());
    let open = build_layout(&TrackSpec {
        elements: vec![crate::editor::kinds::ElementKind::Straight.create(8.0)],
        ..TrackSpec::default()
    })
    .unwrap();
    let error = export_layout(&open, dir.path(), "x").unwrap_err();
    assert!(error.contains("close the track"), "{error}");
}
