//! Tests for the README.

use super::*;
use crate::export::intermediate::test_support::rich;
use serde_json::json;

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
    assert!(text.contains("## Conventions") && text.contains("## Aerial photo"));
}

#[test]
fn every_file_is_described_in_the_table() {
    let id = "t";
    let files: Vec<TrackFile> = [
        format!("{id}{DOCUMENT_SUFFIX}"),
        HEIGHTMAP_FILE.to_owned(),
        format!("{id}{ZIP_SUFFIX}"),
        format!("{id}{SAVE_SUFFIX}"),
        "t_aerial.jpg".to_owned(),
        "stb-intermediate.schema.0.1.3.json".to_owned(),
    ]
    .into_iter()
    .map(|path| TrackFile {
        path,
        bytes: Vec::new(),
    })
    .collect();
    let doc = json!({"aerialPhoto": {"file": "t_aerial.jpg"}});
    let table = contents_table(id, &files, &doc);
    // One row per file, then the README and the checksums.
    assert_eq!(table.lines().count(), 2 + files.len() + 2);
    for file in &files {
        assert!(table.contains(&format!("`{}`", file.path)));
    }
    assert!(describe(id, "t.stb-intermediate.json", &doc).contains("contract"));
    assert!(describe(id, HEIGHTMAP_FILE, &doc).contains("float32"));
    assert!(describe(id, "t_ac.zip", &doc).contains("AC1"));
    assert!(describe(id, "t.stbtrack", &doc).contains("aerial photo included"));
    assert!(describe(id, "t_aerial.jpg", &doc).contains("aerial photo"));
    assert!(describe(id, "other", &doc).contains("schema"));
}

#[test]
fn the_aerial_section_names_the_file_or_says_there_is_none() {
    let with = aerial_section(&json!({"aerialPhoto": {"file": "t_aerial.jpg"}}));
    assert!(with.contains("`t_aerial.jpg`") && with.contains("`aerialPhoto`"));
    assert_eq!(
        aerial_section(&json!({})),
        "This track has no aerial photo."
    );
}
