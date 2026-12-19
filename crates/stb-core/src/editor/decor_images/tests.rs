//! Unit tests for the parent module.
use super::*;
use crate::editor::{FileMeta, open_file};
use crate::pit::test_support::{ids, stadium_spec};
use crate::scenery::StructureKind;
use crate::scenery::custom::to_png;
use crate::texture::{Image, encode_png};

/// A document holding the stadium.
fn doc() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// A two by two picture as PNG bytes.
fn picture() -> Vec<u8> {
    let image = Image::new(2, 2, vec![180; 16]).unwrap();
    to_png(&encode_png(&image).unwrap()).unwrap()
}

#[test]
fn a_hoarding_shows_a_picture_and_keeps_its_lettering() {
    let mut d = doc();
    let id = d.add_structure(StructureKind::Hoarding, 0.0, 0.0).unwrap();
    d.set_sign_image(&id, "logo.png", &picture()).unwrap();
    let face = d.structures()[0].face.clone().unwrap();
    assert_eq!(face.image.as_deref(), Some("i1"));
    assert_eq!(d.structure_image(&id).unwrap().name, "logo.png");
    // Taking it off brings the lettering back.
    d.clear_sign_image(&id).unwrap();
    assert_eq!(d.structures()[0].face.as_ref().unwrap().image, None);
    assert!(d.structure_image(&id).is_none());
    assert_eq!(d.images().len(), 1);
}

#[test]
fn only_wide_signs_take_a_picture_and_bad_files_are_refused() {
    let mut d = doc();
    let board = d
        .add_structure(StructureKind::BrakingBoard, 0.0, 0.0)
        .unwrap();
    assert!(d.set_sign_image(&board, "a.png", &picture()).is_err());
    let cone = d.add_structure(StructureKind::Cone, 0.0, 0.0).unwrap();
    assert!(d.set_sign_image(&cone, "a.png", &picture()).is_err());
    let banner = d.add_structure(StructureKind::Banner, 0.0, 0.0).unwrap();
    assert!(d.set_sign_image(&banner, "a.gif", b"GIF89a").is_err());
    assert!(d.set_sign_image("s99", "a.png", &picture()).is_err());
    // Nothing was kept by the refusals.
    assert!(d.images().is_empty());
}

#[test]
fn the_limit_on_pictures_holds() {
    let mut d = doc();
    let id = d.add_structure(StructureKind::Hoarding, 0.0, 0.0).unwrap();
    for _ in 0..MAX_DECOR_IMAGES {
        d.set_sign_image(&id, "a.png", &picture()).unwrap();
    }
    assert!(d.set_sign_image(&id, "a.png", &picture()).is_err());
    assert_eq!(d.image("i16").map(|i| i.id.as_str()), Some("i16"));
}

#[test]
fn text_edits_keep_the_picture_and_an_unknown_one_is_refused() {
    let mut d = doc();
    let id = d.add_structure(StructureKind::Hoarding, 0.0, 0.0).unwrap();
    d.set_sign_image(&id, "a.png", &picture()).unwrap();
    let mut face = d.structures()[0].face.clone().unwrap();
    face.text = "OPEN".into();
    d.set_structure_face(&id, face.clone()).unwrap();
    assert_eq!(
        d.structures()[0].face.as_ref().unwrap().image.as_deref(),
        Some("i1")
    );
    face.image = Some("i9".into());
    assert!(d.set_structure_face(&id, face).is_err());
}

#[test]
fn only_pictures_in_use_are_saved_and_they_read_back() {
    let mut d = doc();
    let id = d.add_structure(StructureKind::Banner, 0.0, 0.0).unwrap();
    d.set_sign_image(&id, "a.png", &picture()).unwrap();
    d.clear_sign_image(&id).unwrap();
    // Unused, so not written.
    assert!(!d.to_file_text("t", "x").contains(IMAGES_FIELD));
    d.set_sign_image(&id, "b.png", &picture()).unwrap();
    let text = d.to_file_text("t", "x");
    let back = open_file(&text).unwrap();
    assert_eq!(back.images().len(), 1);
    assert_eq!(back.images()[0].name, "b.png");
    assert_eq!(
        back.structures()[0].face.as_ref().unwrap().image.as_deref(),
        Some("i2")
    );
}

#[test]
fn a_sign_whose_picture_is_missing_shows_its_lettering_on_open() {
    let mut d = doc();
    let id = d.add_structure(StructureKind::Hoarding, 0.0, 0.0).unwrap();
    d.set_sign_image(&id, "a.png", &picture()).unwrap();
    let mut saved: Value = serde_json::from_str(&d.to_file_text("t", "x")).unwrap();
    saved["scenario"]
        .as_object_mut()
        .unwrap()
        .remove(IMAGES_FIELD);
    let back = open_file(&saved.to_string()).unwrap();
    assert_eq!(back.structures().len(), 1);
    assert_eq!(back.structures()[0].face.as_ref().unwrap().image, None);
}

#[test]
fn damaged_or_repeated_pictures_stay_extras() {
    let mut extras = Map::new();
    extras.insert(IMAGES_FIELD.into(), json!([{ "id": "i1" }]));
    assert!(take_images(&mut extras).is_empty());
    assert!(extras.contains_key(IMAGES_FIELD));
    let one =
        serde_json::to_value(DecorImage::from_file("i1", "a.png", &picture()).unwrap()).unwrap();
    extras.insert(IMAGES_FIELD.into(), json!([one.clone(), one.clone()]));
    assert!(take_images(&mut extras).is_empty());
    extras.insert(IMAGES_FIELD.into(), json!([one]));
    assert_eq!(take_images(&mut extras).len(), 1);
    assert!(take_images(&mut Map::new()).is_empty());
}

#[test]
fn adding_and_removing_a_picture_are_undo_steps() {
    let mut editor = Editor::default();
    editor.open(doc(), 0).unwrap();
    let id = editor
        .add_structure(StructureKind::Hoarding, (0.0, 0.0), 10)
        .unwrap();
    editor
        .set_sign_image(&id, "a.png", &picture(), 2_000)
        .unwrap();
    editor.clear_sign_image(&id, 4_000).unwrap();
    assert!(editor.undo());
    assert!(editor.document().structure_image(&id).is_some());
    assert!(editor.undo());
    assert!(editor.document().images().is_empty());
    assert!(
        editor
            .set_sign_image("s9", "a.png", &picture(), 6_000)
            .is_err()
    );
}
