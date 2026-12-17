//! Tests for the aerial photo's description and file.

use super::*;
use crate::editor::open_file;

/// A track whose background photo is a three-byte "image" of the given type.
fn editor_with(media_type: &str, data: &str) -> Editor {
    let text = format!(
        r#"{{"format": "stb-file", "version": 1, "kind": "track", "name": "p",
  "createdAt": "2026-12-15T00:00:00Z", "assets": {{"img": {{"dataUrl": "data:{media_type};base64,{data}"}}}},
  "scenario": {{"format": "stb-track", "version": 2,
  "background": {{"assetId": "img", "centreX": 12.5, "centreY": -3.0, "rotationRad": 0.5,
    "widthM": 400.0, "aspect": 0.5, "opacity": 0.5, "locked": false, "hidden": true}},
  "track": {{"closed": true, "elements": [
    {{"kind": "straight", "widthM": 10, "lengthM": 300, "id": "e0"}}]}}}}}}"#
    );
    let mut editor = Editor::default();
    editor.open(open_file(&text).unwrap(), 0).unwrap();
    editor
}

#[test]
fn the_photo_becomes_a_file_and_a_placement() {
    let editor = editor_with("image/jpeg", "AQID");
    let (value, file) = aerial_photo(&editor, "trk").expect("a photo");
    // The file holds the image bytes, named after the track.
    assert_eq!(file.path, "trk_aerial.jpg");
    assert_eq!(file.bytes, vec![1, 2, 3]);
    // The placement is the editor's, with the height from the shape.
    assert_eq!(value["file"], "trk_aerial.jpg");
    assert_eq!(value["mediaType"], "image/jpeg");
    assert_eq!(value["centreM"], json!([12.5, -3.0]));
    assert_eq!(value["widthM"], 400.0);
    assert_eq!(value["heightM"], 200.0);
    assert_eq!(value["rotationRad"], 0.5);
}

#[test]
fn each_media_type_has_its_extension() {
    for (media_type, ext) in EXTENSIONS {
        let editor = editor_with(media_type, "AQID");
        let (_, file) = aerial_photo(&editor, "t").expect("a photo");
        assert!(file.path.ends_with(&format!(".{ext}")), "{}", file.path);
    }
}

#[test]
fn a_track_without_a_photo_has_none() {
    assert!(aerial_photo(&Editor::default(), "t").is_none());
}

#[test]
fn a_photo_whose_image_the_save_lacks_has_none() {
    // The placement names an asset the file does not hold.
    let text = r#"{"format": "stb-file", "version": 1, "kind": "track", "name": "p",
  "createdAt": "2026-12-15T00:00:00Z",
  "scenario": {"format": "stb-track", "version": 2,
  "background": {"assetId": "gone", "centreX": 0.0, "centreY": 0.0, "rotationRad": 0.0,
    "widthM": 400.0, "aspect": 1.0, "opacity": 0.5, "locked": false, "hidden": false},
  "track": {"closed": true, "elements": [
    {"kind": "straight", "widthM": 10, "lengthM": 300, "id": "e0"}]}}}"#;
    let mut editor = Editor::default();
    editor.open(open_file(text).unwrap(), 0).unwrap();
    assert!(editor.document().photo().is_some());
    assert!(aerial_photo(&editor, "t").is_none());
}
