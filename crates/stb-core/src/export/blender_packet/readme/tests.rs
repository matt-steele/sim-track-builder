//! Tests for the README.

use super::*;
use crate::export::intermediate::test_support::rich;

#[test]
fn the_readme_names_the_schema_the_track_and_its_counts() {
    let b = rich();
    let text = readme_text(&b.packet.document, &[]);
    assert!(text.contains(&format!("{SCHEMA_NAME} {SCHEMA_VERSION}")));
    assert!(
        text.contains(crate::export::intermediate::test_support::TEST_ID)
            || text.contains("Blender Toolkit work packet")
    );
    let kerbs = b.packet.document["kerbs"].as_array().unwrap().len();
    assert!(text.contains(&format!("{kerbs} kerbs")), "{text}");
    assert!(text.contains("## Conventions") && text.contains("## No photo"));
}

#[test]
fn every_file_is_described_in_the_table() {
    let id = "t";
    let files: Vec<TrackFile> = [
        format!("{id}{DOCUMENT_SUFFIX}"),
        HEIGHTMAP_FILE.to_owned(),
        format!("{id}{ZIP_SUFFIX}"),
        format!("{id}{SAVE_SUFFIX}"),
        "stb-intermediate.schema.0.1.2.json".to_owned(),
    ]
    .into_iter()
    .map(|path| TrackFile {
        path,
        bytes: Vec::new(),
    })
    .collect();
    let table = contents_table(id, &files);
    // One row per file, then the README and the checksums.
    assert_eq!(table.lines().count(), 2 + files.len() + 2);
    for file in &files {
        assert!(table.contains(&format!("`{}`", file.path)));
    }
    assert!(describe(id, "t.stb-intermediate.json").contains("contract"));
    assert!(describe(id, HEIGHTMAP_FILE).contains("float32"));
    assert!(describe(id, "t_ac.zip").contains("AC1"));
    assert!(describe(id, "t_photofree.stbtrack").contains("photo-free"));
    assert!(describe(id, "other").contains("schema"));
}
