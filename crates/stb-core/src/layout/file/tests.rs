//! Unit tests for reading track files.

use super::*;

/// A minimal save with one straight.
const SAVE: &str = r#"{"format":"stb-track","version":2,"track":{"elements":[{"id":"a","kind":"straight","widthM":8,"lengthM":50}]}}"#;

#[test]
fn reads_bare_saves_and_app_files() {
    let track = parse_track_file(SAVE).unwrap();
    assert_eq!(track.elements.len(), 1);
    let app = format!(r#"{{"format":"stb-file","version":1,"kind":"track","scenario":{SAVE}}}"#);
    assert_eq!(parse_track_file(&app).unwrap(), track);
}

#[test]
fn reads_every_bundled_preset() {
    for entry in
        std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../presets/tracks")).unwrap()
    {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        assert!(parse_track_file(&text).unwrap().elements.len() >= 2);
    }
}

#[test]
fn refuses_bad_files() {
    assert!(matches!(
        parse_track_file("nope"),
        Err(FileError::BadJson(_))
    ));
    assert!(matches!(
        parse_track_file(r#"{"format":"other"}"#),
        Err(FileError::Unsupported(_))
    ));
    let future = SAVE.replace("\"version\":2", "\"version\":9");
    assert!(matches!(
        parse_track_file(&future),
        Err(FileError::Unsupported(_))
    ));
    let future_app = r#"{"format":"stb-file","version":5,"scenario":{}}"#;
    assert!(matches!(
        parse_track_file(future_app),
        Err(FileError::Unsupported(_))
    ));
    let missing = r#"{"format":"stb-file","version":1}"#;
    assert!(matches!(
        parse_track_file(missing),
        Err(FileError::Unsupported(_))
    ));
    let bad_kind = SAVE.replace("straight", "loop");
    assert!(matches!(
        parse_track_file(&bad_kind),
        Err(FileError::BadJson(_))
    ));
    let huge = " ".repeat(MAX_FILE_BYTES + 1);
    assert_eq!(parse_track_file(&huge), Err(FileError::TooLarge));
    for e in [
        FileError::TooLarge,
        FileError::BadJson("x".into()),
        FileError::Unsupported("y".into()),
    ] {
        assert!(!e.to_string().is_empty());
    }
}
