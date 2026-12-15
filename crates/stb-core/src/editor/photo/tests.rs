//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{Editor, FileMeta, open_file};
use crate::pit::test_support::{ids, stadium_spec};

/// A small JPEG-typed image (the bytes need not decode here).
fn image() -> ImageAsset {
    ImageAsset::from_bytes("image/jpeg", &[1, 2, 3, 4]).unwrap()
}

/// The stadium document with a photo covering a 200 m square at the origin.
fn document() -> Document {
    let mut doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    let track = PlanBox {
        min_x: -100.0,
        min_y: -100.0,
        max_x: 100.0,
        max_y: 100.0,
    };
    doc.set_photo(image(), 0.5, Some(track)).unwrap();
    doc
}

/// The document's placement.
fn placement(doc: &Document) -> &Placement {
    &doc.photo().unwrap().placement
}

/// A web app file holding a background and its embedded image, plus another asset.
fn web_file() -> String {
    json!({
        "format": "stb-file", "version": 1, "kind": "track", "name": "Traced",
        "createdAt": "2026-01-01T00:00:00Z",
        "scenario": {
            "format": "stb-track", "version": 2,
            "track": serde_json::to_value(stadium_spec()).unwrap(),
            "background": {
                "assetId": "img-a", "centreX": 5.0, "centreY": -7.0, "rotationRad": 0.25,
                "widthM": 300.0, "aspect": 0.75, "opacity": 0.6, "locked": true, "hidden": false
            }
        },
        "assets": {
            "img-a": { "dataUrl": "data:image/jpeg;base64,AQID" },
            "img-other": { "dataUrl": "data:image/png;base64,AA==" }
        }
    })
    .to_string()
}

#[test]
fn a_web_file_opens_with_its_photo_and_saves_back_the_same() {
    // The placement and image read in; the other asset stays kept.
    let doc = open_file(&web_file()).unwrap();
    let photo = doc.photo().unwrap();
    assert_eq!(photo.placement.centre(), (5.0, -7.0));
    assert!(photo.placement.locked);
    assert_eq!(
        photo.image.as_ref().unwrap().bytes().unwrap(),
        vec![1, 2, 3]
    );
    assert!(!doc.meta.scenario_extras.contains_key(PHOTO_FIELD));
    assert!(doc.meta.assets.as_ref().unwrap().get("img-a").is_none());
    // Saving writes both back where the web app looks for them.
    let saved: Value = serde_json::from_str(&doc.to_file_text("", "2026-12-15T00:00:00Z")).unwrap();
    assert_eq!(saved["scenario"]["background"]["widthM"], json!(300.0));
    assert_eq!(
        saved["assets"]["img-a"]["dataUrl"],
        json!("data:image/jpeg;base64,AQID")
    );
    assert!(saved["assets"]["img-other"].is_object());
    // And it reopens the same.
    let again = open_file(&saved.to_string()).unwrap();
    assert_eq!(again.photo(), doc.photo());
}

#[test]
fn take_photo_leaves_bad_fields_and_missing_images_alone() {
    // A damaged placement stays an extra, and its asset stays kept.
    let mut extras = Map::new();
    extras.insert(
        PHOTO_FIELD.to_owned(),
        json!({ "assetId": "img-a", "widthM": -1 }),
    );
    let mut assets = Some(json!({ "img-a": { "dataUrl": "data:image/jpeg;base64,AQID" } }));
    assert!(take_photo(&mut extras, &mut assets).is_none());
    assert!(extras.contains_key(PHOTO_FIELD));
    assert!(assets.as_ref().unwrap().get("img-a").is_some());
    // No field at all: nothing.
    assert!(take_photo(&mut Map::new(), &mut None).is_none());
    // A good placement whose image is missing or unusable keeps the placement only.
    let good = json!({
        "assetId": "img-a", "centreX": 0.0, "centreY": 0.0, "rotationRad": 0.0,
        "widthM": 50.0, "aspect": 1.0, "opacity": 0.5
    });
    let mut extras = Map::new();
    extras.insert(PHOTO_FIELD.to_owned(), good);
    let mut assets = Some(json!({ "img-a": { "dataUrl": "not a data url" } }));
    let photo = take_photo(&mut extras, &mut assets).unwrap();
    assert!(photo.image.is_none());
    assert!(assets.as_ref().unwrap().get("img-a").is_some());
}

#[test]
fn take_asset_drops_an_emptied_map() {
    let mut assets = Some(json!({ "img-a": {} }));
    take_asset(&mut assets, "img-a");
    assert!(assets.is_none());
    let mut assets = Some(json!({ "img-a": {}, "img-b": {} }));
    take_asset(&mut assets, "img-a");
    assert_eq!(assets, Some(json!({ "img-b": {} })));
    let mut none = None;
    take_asset(&mut none, "img-a");
    assert!(none.is_none());
}

#[test]
fn a_document_with_no_photo_writes_no_field_and_keeps_its_assets() {
    let mut doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    let mut save = Map::new();
    doc.write_photo(&mut save);
    assert!(save.is_empty());
    assert_eq!(doc.assets_value(), None);
    doc.meta.assets = Some(json!({ "img-x": {} }));
    assert_eq!(doc.assets_value(), Some(json!({ "img-x": {} })));
}

#[test]
fn a_new_photo_covers_the_track_and_replacing_starts_afresh() {
    let mut doc = document();
    let p = placement(&doc).clone();
    assert_eq!((p.centre(), p.width_m, p.aspect), ((0.0, 0.0), 400.0, 0.5));
    assert_eq!(p.asset_id, image().id());
    // Replace with another image: a fresh placement for its own shape.
    doc.move_photo((50.0, 50.0)).unwrap();
    let other = ImageAsset::from_bytes("image/png", &[9]).unwrap();
    doc.set_photo(other.clone(), 1.0, None).unwrap();
    assert_eq!(placement(&doc).asset_id, other.id());
    assert_eq!(placement(&doc).centre(), (0.0, 0.0));
    // A bad shape changes nothing.
    let before = doc.clone();
    assert!(doc.set_photo(image(), 0.0, None).is_err());
    assert_eq!(doc, before);
}

#[test]
fn placing_edits_change_one_thing_and_refuse_bad_values() {
    let mut doc = document();
    doc.move_photo((3.0, 4.0)).unwrap();
    doc.turn_photo(0.5).unwrap();
    doc.scale_photo(120.0).unwrap();
    let p = placement(&doc);
    assert_eq!(
        (p.centre(), p.rotation_rad, p.width_m),
        ((3.0, 4.0), 0.5, 120.0)
    );
    let before = doc.clone();
    assert!(doc.move_photo((f64::NAN, 0.0)).is_err());
    assert!(doc.turn_photo(f64::INFINITY).is_err());
    assert!(doc.scale_photo(1.0).is_err());
    assert!(doc.scale_photo(f64::NAN).is_err());
    assert_eq!(doc, before);
}

#[test]
fn two_marks_scale_the_document_photo() {
    let mut doc = document();
    doc.scale_photo_by_marks((0.0, 0.0), (100.0, 0.0), 50.0)
        .unwrap();
    assert_eq!(placement(&doc).width_m, 200.0);
    let err = doc
        .scale_photo_by_marks((0.0, 0.0), (0.0, 0.0), 50.0)
        .unwrap_err();
    assert!(err.to_string().contains("apart"));
}

#[test]
fn a_locked_photo_refuses_placing_but_not_drawing_edits() {
    let mut doc = document();
    doc.set_photo_locked(true).unwrap();
    let before = doc.clone();
    for err in [
        doc.move_photo((1.0, 1.0)).unwrap_err(),
        doc.turn_photo(1.0).unwrap_err(),
        doc.scale_photo(100.0).unwrap_err(),
        doc.scale_photo_by_marks((0.0, 0.0), (10.0, 0.0), 5.0)
            .unwrap_err(),
    ] {
        assert!(err.to_string().contains("locked"));
    }
    assert_eq!(doc, before);
    // Opacity and hiding still work.
    doc.set_photo_opacity(0.3).unwrap();
    doc.set_photo_hidden(true).unwrap();
    let p = placement(&doc);
    assert_eq!((p.opacity, p.hidden, p.locked), (0.3, true, true));
    doc.set_photo_locked(false).unwrap();
    doc.move_photo((1.0, 1.0)).unwrap();
}

#[test]
fn opacity_stays_in_range() {
    let mut doc = document();
    for bad in [0.0, 1.5, f64::NAN] {
        assert!(doc.set_photo_opacity(bad).is_err());
    }
    doc.set_photo_opacity(1.0).unwrap();
    assert_eq!(placement(&doc).opacity, 1.0);
}

#[test]
fn edits_without_a_photo_say_so() {
    let mut doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    for err in [
        doc.remove_photo().unwrap_err(),
        doc.move_photo((0.0, 0.0)).unwrap_err(),
        doc.set_photo_hidden(true).unwrap_err(),
    ] {
        assert!(err.to_string().contains("no background photo"));
    }
}

#[test]
fn remove_drops_the_photo_and_its_image_from_the_file() {
    let mut doc = document();
    doc.remove_photo().unwrap();
    assert!(doc.photo().is_none());
    let saved: Value = serde_json::from_str(&doc.to_file_text("", "2026-12-15T00:00:00Z")).unwrap();
    assert!(saved.get("assets").is_none());
    assert!(saved["scenario"].get(PHOTO_FIELD).is_none());
}

#[test]
fn the_photo_stays_put_when_the_track_changes() {
    // The photo is in the world, so reversing or trimming the track leaves it alone.
    let mut ed = Editor::default();
    ed.open(document(), 0).unwrap();
    let before = ed.document().photo().cloned();
    ed.reverse_direction(0).unwrap();
    ed.remove(2, 10_000).unwrap();
    assert_eq!(ed.document().photo().cloned(), before);
}

#[test]
fn photo_errors_become_edit_errors_with_their_message() {
    let err: EditError = PhotoError::NoPhoto.into();
    assert_eq!(err, EditError::BadField(PhotoError::NoPhoto.to_string()));
    assert!(finite(&[1.0, 2.0], "x").is_ok());
    assert_eq!(finite(&[f64::NAN], "x"), Err(PhotoError::BadNumber("x")));
}
