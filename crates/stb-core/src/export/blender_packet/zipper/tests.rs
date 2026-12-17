//! Tests for the zip.

use super::*;
use crate::export::TrackFile;
use std::io::Read;

/// A folder of two files, given out of path order.
fn folder() -> TrackFiles {
    TrackFiles {
        id: "z".to_owned(),
        files: vec![
            TrackFile {
                path: "data/b.ini".to_owned(),
                bytes: b"[B]\n".repeat(50),
            },
            TrackFile {
                path: "a.kn5".to_owned(),
                bytes: vec![1, 2, 3, 4],
            },
        ],
    }
}

#[test]
fn the_zip_holds_every_file_at_its_path_with_its_bytes() {
    let bytes = zip_files(&folder()).expect("zips");
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("reads back");
    assert_eq!(archive.len(), 2);
    let mut text = String::new();
    archive
        .by_name("data/b.ini")
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    assert_eq!(text, "[B]\n".repeat(50));
    let mut raw = Vec::new();
    archive
        .by_name("a.kn5")
        .unwrap()
        .read_to_end(&mut raw)
        .unwrap();
    assert_eq!(raw, vec![1, 2, 3, 4]);
}

#[test]
fn entries_are_in_path_order_and_the_bytes_do_not_depend_on_file_order() {
    let mut reversed = folder();
    reversed.files.reverse();
    // The same folder in another order zips to the same bytes, so a packet can be hashed.
    assert_eq!(zip_files(&folder()).unwrap(), zip_files(&reversed).unwrap());
    let mut archive = zip::ZipArchive::new(Cursor::new(zip_files(&folder()).unwrap())).unwrap();
    let names: Vec<String> = (0..archive.len())
        .map(|i| {
            archive
                .by_index(i)
                .unwrap()
                .name()
                .expect("a name")
                .into_owned()
        })
        .collect();
    assert_eq!(names, vec!["a.kn5", "data/b.ini"]);
}

#[test]
fn repeated_data_is_compressed() {
    // Ten kilobytes of one byte is far smaller once deflated.
    let files = TrackFiles {
        id: "z".to_owned(),
        files: vec![TrackFile {
            path: "flat.bin".to_owned(),
            bytes: vec![7; 10_000],
        }],
    };
    let bytes = zip_files(&files).unwrap();
    assert!(bytes.len() < 1_000, "{} bytes", bytes.len());
}
