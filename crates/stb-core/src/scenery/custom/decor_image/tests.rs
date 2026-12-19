//! Unit tests for the parent module.
use super::*;
use crate::scenery::custom::image::tests::sample_png;

#[test]
fn a_png_is_kept_as_a_checked_png() {
    let image = DecorImage::from_file("i1", "logo.png", &sample_png()).unwrap();
    assert_eq!((image.id.as_str(), image.name.as_str()), ("i1", "logo.png"));
    assert!(image.png.starts_with(&[0x89, b'P', b'N', b'G']));
}

#[test]
fn other_types_damaged_files_and_huge_files_are_refused() {
    assert!(matches!(
        DecorImage::from_file("i1", "a.gif", b"GIF89a"),
        Err(LoadError::Unreadable(_))
    ));
    let huge = vec![0_u8; MAX_MESH_FILE_BYTES + 1];
    assert_eq!(
        DecorImage::from_file("i1", "a.png", &huge),
        Err(LoadError::TooLarge)
    );
}

#[test]
fn a_picture_saves_and_reads_back() {
    let image = DecorImage::from_file("i2", "logo.png", &sample_png()).unwrap();
    let json = serde_json::to_value(&image).unwrap();
    assert!(json["png"].is_string());
    let back: DecorImage = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(back, image);
    // A damaged picture does not read.
    let mut bad = json.clone();
    bad["png"] = "@@".into();
    assert!(serde_json::from_value::<DecorImage>(bad).is_err());
    let mut bad = json;
    bad["png"] = "AAAA".into();
    assert!(serde_json::from_value::<DecorImage>(bad).is_err());
}
