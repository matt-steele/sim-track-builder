//! Tests for the packet build with an aerial photo.

use super::*;
use crate::editor::open_file;
use crate::export::ExportSpec;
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
fn the_packet_build_gives_a_folder_and_a_document_that_names_the_photo() {
    let (built, packet) = photo_editor()
        .build_intermediate(&ExportSpec::new("with_photo"))
        .expect("builds");
    assert!(built.files.get("with_photo.kn5").is_some());
    assert_eq!(packet.document["schema"]["version"], SCHEMA_VERSION);
    // The document names the photo's file and the file holds its bytes.
    assert_eq!(
        packet.document["aerialPhoto"]["file"],
        "with_photo_aerial.jpg"
    );
    assert_eq!(packet.aerial.expect("the photo").bytes, vec![1, 2, 3]);
}

#[test]
fn a_packet_build_lays_its_files_under_a_blender_folder_with_the_photo_in_it() {
    let packet = photo_editor()
        .build_blender_packet(
            &ExportSpec::new("photo_pkt"),
            "Photo",
            "2026-12-17T00:00:00.000Z",
        )
        .expect("builds");
    assert_eq!(packet.files.id, "photo_pkt_blender");
    assert!(packet.length_m > 0.0);
    // The photo is a file of its own, and the save keeps it too.
    let find = |name: &str| packet.files.files.iter().find(|f| f.path == name);
    assert_eq!(find("photo_pkt_aerial.jpg").unwrap().bytes, vec![1, 2, 3]);
    let save = std::str::from_utf8(&find("photo_pkt.stbtrack").unwrap().bytes).unwrap();
    assert!(save.contains("dataUrl") && save.contains("site_photo"));
    // The checksums list the photo.
    let sums = std::str::from_utf8(&find("SHA256SUMS").unwrap().bytes).unwrap();
    assert!(sums.contains("photo_pkt_aerial.jpg"));
}
