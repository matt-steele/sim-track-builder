//! Tests for the packet's files.

use super::*;
use crate::export::intermediate::test_support::{TEST_ID, rich};
use std::io::Cursor;

#[test]
fn the_packet_has_every_file_and_the_checksums_cover_them_all() {
    let b = rich();
    let files = packet_files(&b.built, &b.packet, "{}").expect("packet");
    let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
    // Step 1: the files, in the order they are described.
    assert_eq!(paths[0], format!("{TEST_ID}{DOCUMENT_SUFFIX}"));
    assert_eq!(paths[1], HEIGHTMAP_FILE);
    assert!(paths.contains(&schema_name().as_str()));
    assert!(paths.contains(&format!("{TEST_ID}{ZIP_SUFFIX}").as_str()));
    assert!(paths.contains(&format!("{TEST_ID}{SAVE_SUFFIX}").as_str()));
    assert_eq!(paths[paths.len() - 2], README_NAME);
    assert_eq!(paths[paths.len() - 1], SUMS_NAME);
    // Step 2: every file but the checksums themselves is listed with its hash.
    let sums = String::from_utf8(files.last().unwrap().bytes.clone()).unwrap();
    for file in &files[..files.len() - 1] {
        let line = format!("{}  {}", sha256_hex(&file.bytes), file.path);
        assert!(sums.contains(&line), "{line}");
    }
}

#[test]
fn a_track_without_imported_ground_has_no_height_file() {
    let b = crate::export::intermediate::test_support::open_road();
    let files = packet_files(&b.built, &b.packet, "{}").expect("packet");
    assert!(files.iter().all(|f| f.path != HEIGHTMAP_FILE));
}

#[test]
fn the_zip_is_the_ac_folder_and_holds_no_save_file() {
    let b = rich();
    let files = packet_files(&b.built, &b.packet, "{}").unwrap();
    let zip_bytes = &files
        .iter()
        .find(|f| f.path.ends_with(ZIP_SUFFIX))
        .unwrap()
        .bytes;
    let mut archive = zip::ZipArchive::new(Cursor::new(zip_bytes.clone())).unwrap();
    assert_eq!(archive.len(), b.built.files.files.len());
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
    assert!(names.contains(&format!("{TEST_ID}.kn5")));
    assert!(names.iter().all(|n| !n.ends_with(".stbtrack")));
}

#[test]
fn the_document_is_written_as_one_line_of_json() {
    let b = rich();
    let files = packet_files(&b.built, &b.packet, "{}").unwrap();
    let text = std::str::from_utf8(&files[0].bytes).unwrap();
    assert!(text.ends_with('\n') && !text[..text.len() - 1].contains('\n'));
    let parsed: serde_json::Value = serde_json::from_str(text).unwrap();
    assert_eq!(parsed, b.packet.document);
}

#[test]
fn the_packet_carries_the_schema_its_document_passes() {
    let b = rich();
    let files = packet_files(&b.built, &b.packet, "{}").unwrap();
    let schema_file = files.iter().find(|f| f.path == schema_name()).unwrap();
    let schema: serde_json::Value = serde_json::from_slice(&schema_file.bytes).unwrap();
    let validator = jsonschema::validator_for(&schema).expect("compiles");
    let errors: Vec<String> = validator
        .iter_errors(&b.packet.document)
        .take(3)
        .map(|e| e.to_string())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn writing_a_packet_makes_its_own_folder() {
    let b = rich();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_packet(dir.path(), &b.built, &b.packet, "{}").expect("writes");
    assert_eq!(
        folder,
        dir.path().join(format!("{TEST_ID}{PACKET_FOLDER_SUFFIX}"))
    );
    assert!(folder.join(README_NAME).is_file());
    assert!(folder.join(SUMS_NAME).is_file());
}
