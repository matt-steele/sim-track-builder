//! Unit tests for the parent module.
use stb_core::texture::{Image, encode_png};

use super::*;

/// A session with a hoarding, and a PNG file in a folder that lives while `dir` does.
fn with_hoarding() -> (Session, String, tempfile::TempDir, String) {
    let mut session = Session::default();
    let id = session.add_structure_at("hoarding", [0.0, 0.0]).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("logo.png");
    let png = encode_png(&Image::new(2, 2, vec![150; 16]).unwrap()).unwrap();
    std::fs::write(&file, png).unwrap();
    let path = file.to_str().unwrap().to_owned();
    (session, id, dir, path)
}

#[test]
fn a_picture_goes_on_a_hoarding_and_comes_off_again() {
    let (mut session, id, _dir, path) = with_hoarding();
    assert!(session.sign_image_png(&id).is_empty());
    session.set_sign_image_file(&id, &path).unwrap();
    assert!(
        session
            .sign_image_png(&id)
            .starts_with(&[0x89, b'P', b'N', b'G'])
    );
    // The inspector's list names the picture, until it comes off.
    assert_eq!(session.structures()[0].image.as_deref(), Some("logo.png"));
    session.clear_sign_image(&id).unwrap();
    assert!(session.sign_image_png(&id).is_empty());
    assert_eq!(session.structures()[0].image, None);
}

#[test]
fn bad_files_and_signs_that_cannot_show_one_say_why() {
    let (mut session, id, dir, path) = with_hoarding();
    assert!(
        session
            .set_sign_image_file(&id, "/no/such.png")
            .unwrap_err()
            .contains("cannot open")
    );
    assert!(
        session
            .set_sign_image_file(&id, dir.path().to_str().unwrap())
            .unwrap_err()
            .contains("ordinary")
    );
    let junk = dir.path().join("junk.png");
    std::fs::write(&junk, b"junk").unwrap();
    assert!(
        session
            .set_sign_image_file(&id, junk.to_str().unwrap())
            .is_err()
    );
    let board = session
        .add_structure_at("brakingBoard", [5.0, 5.0])
        .unwrap();
    assert!(session.set_sign_image_file(&board, &path).is_err());
    assert!(session.clear_sign_image("s99").is_err());
    assert!(session.sign_image_png("s99").is_empty());
}

#[test]
fn the_card_offers_png_and_jpeg() {
    assert_eq!(Session::sign_image_extensions(), ["png", "jpg", "jpeg"]);
}
