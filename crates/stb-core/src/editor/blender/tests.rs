//! Tests for the photo-free copy and the packet build.

use super::*;
use crate::editor::open_file;
use crate::export::SCHEMA_VERSION;

/// A small circuit that has a background photo and the site photo ground.
const WITH_PHOTO: &str = r#"{"format": "stb-file", "version": 1, "kind": "track", "name": "photo",
  "createdAt": "2026-12-15T00:00:00Z", "assets": {"img": {"dataUrl": "data:image/jpeg;base64,AQID"},
  "other": {"dataUrl": "data:image/png;base64,AA=="}},
  "scenario": {"format": "stb-track", "version": 2, "groundMaterial": "site_photo",
  "background": {"assetId": "img", "centreX": 0.0, "centreY": 0.0, "rotationRad": 0.0,
    "widthM": 400.0, "aspect": 1.0, "opacity": 0.5, "locked": false, "hidden": false},
  "track": {"closed": true, "elements": [
    {"kind": "straight", "widthM": 10, "lengthM": 300, "id": "e0"},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single", "id": "e1"},
    {"kind": "straight", "widthM": 10, "lengthM": 300, "id": "e2"},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single", "id": "e3"}]}}}"#;

/// An editor holding the photo track.
fn photo_editor() -> Editor {
    let mut editor = Editor::default();
    editor.open(open_file(WITH_PHOTO).unwrap(), 0).unwrap();
    editor
}

#[test]
fn the_photo_free_copy_has_no_photo_and_no_embedded_images() {
    let editor = photo_editor();
    // Step 1: the original really has them, so the test means something.
    assert!(editor.document().photo().is_some());
    // Step 2: the copy has neither the photo nor any asset, and its save says so.
    let free = editor.photo_free();
    assert!(free.document().photo().is_none());
    let saved = free.document().to_file_text("free", "2026-12-17T00:00:00Z");
    assert!(
        !saved.contains("dataUrl") && !saved.contains("background"),
        "{saved}"
    );
    // Step 3: the original is untouched.
    assert!(editor.document().photo().is_some());
}

#[test]
fn a_photo_ground_becomes_the_library_ground() {
    let editor = photo_editor();
    assert!(editor.document().ground_material().needs_photo());
    assert_eq!(
        editor.photo_free().document().ground_material(),
        PHOTO_FREE_GROUND
    );
}

#[test]
fn another_ground_is_kept() {
    // The same track, with a library ground chosen instead of the photo.
    let text = WITH_PHOTO.replace("site_photo", "dry_dirt");
    let mut editor = Editor::default();
    editor.open(open_file(&text).unwrap(), 0).unwrap();
    assert_eq!(
        editor.photo_free().document().ground_material(),
        GroundMaterial::DryDirt
    );
}

#[test]
fn the_packet_build_gives_a_folder_and_a_document_from_the_photo_free_track() {
    let (built, packet) = photo_editor()
        .build_intermediate(&ExportSpec::new("photo_free"))
        .expect("builds");
    assert!(built.files.get("photo_free.kn5").is_some());
    assert_eq!(packet.document["schema"]["version"], SCHEMA_VERSION);
    // No file in the folder is the source save, so no photo can be inside it.
    assert!(
        built
            .files
            .files
            .iter()
            .all(|f| !f.path.ends_with(".stbtrack"))
    );
}
