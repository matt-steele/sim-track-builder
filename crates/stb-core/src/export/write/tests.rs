//! Unit tests for writing the folder.

use super::*;
use crate::export::TrackFile;

/// A two-file folder with a nested path.
fn files(id: &str, second: &str) -> TrackFiles {
    TrackFiles {
        id: id.into(),
        files: vec![
            TrackFile {
                path: "a.txt".into(),
                bytes: b"one".to_vec(),
            },
            TrackFile {
                path: second.into(),
                bytes: b"two".to_vec(),
            },
        ],
    }
}

#[test]
fn writes_files_and_creates_folders() {
    let dir = tempfile::tempdir().unwrap();
    let root = write_files(dir.path(), &files("t", "x/y/b.txt")).unwrap();
    assert_eq!(root, dir.path().join("t"));
    assert_eq!(std::fs::read(root.join("a.txt")).unwrap(), b"one");
    assert_eq!(std::fs::read(root.join("x/y/b.txt")).unwrap(), b"two");
}

#[test]
fn refuses_paths_that_escape_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    for (id, path) in [
        ("", "b"),
        ("t", ""),
        ("t", "../evil"),
        ("t", "/abs"),
        ("..", "b"),
        ("a/..", "b"),
    ] {
        assert!(
            matches!(
                write_files(dir.path(), &files(id, path)),
                Err(ExportError::Verify(_))
            ),
            "{id} {path}"
        );
    }
}

#[test]
fn reports_io_errors() {
    // The output "folder" is a file, so creating the track folder fails.
    let dir = tempfile::tempdir().unwrap();
    let blocker = dir.path().join("blocker");
    std::fs::write(&blocker, b"x").unwrap();
    assert!(matches!(
        write_files(&blocker, &files("t", "b.txt")),
        Err(ExportError::Io(_))
    ));
}
