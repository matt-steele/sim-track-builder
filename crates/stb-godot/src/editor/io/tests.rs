//! Unit tests for track files.

use super::*;
use crate::editor::kinds::ElementKind;

#[test]
fn saves_round_trip_and_carry_ids() {
    let track = TrackSpec {
        elements: vec![
            ElementKind::Straight.create(8.0),
            ElementKind::Corner.create(8.0),
        ],
        closed: true,
        ..TrackSpec::default()
    };
    let text = save_text(&track);
    assert!(text.contains("\"id\": \"e2\""));
    assert!(text.contains("\"format\": \"stb-track\""));
    assert_eq!(load_text(&text).unwrap(), track);
}

#[test]
fn presets_load() {
    let text = include_str!("../../../../../presets/tracks/03-medium-90.stbtrack");
    assert_eq!(load_text(text).unwrap().elements.len(), 3);
    assert!(load_text("not json").is_err());
}

#[test]
fn files_are_read_and_written() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.stbtrack");
    write_file(&path, "hello").unwrap();
    assert_eq!(read_file(&path).unwrap(), "hello");
    assert!(read_file(&dir.path().join("missing")).is_err());
    assert!(write_file(&dir.path().join("no/such/dir/t"), "x").is_err());
    std::fs::File::create(&path)
        .unwrap()
        .set_len(MAX_FILE_BYTES as u64 + 1)
        .unwrap();
    assert!(read_file(&path).unwrap_err().contains("larger"));
}
