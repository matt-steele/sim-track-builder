//! Unit tests for the parent module.
use super::*;
use crate::texture::Image;

/// A small PNG for tests in this crate: two by two pixels.
pub(in crate::scenery::custom) fn sample_png() -> Vec<u8> {
    let rgba = vec![
        255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
    ];
    encode_png(&Image::new(2, 2, rgba).unwrap()).unwrap()
}

#[test]
fn a_png_comes_out_a_png_of_the_same_size() {
    let out = to_png(&sample_png()).unwrap();
    assert!(out.starts_with(PNG_MAGIC));
    let image = crate::texture::decode_png(&out).unwrap();
    assert_eq!((image.width(), image.height()), (2, 2));
}

#[test]
fn other_types_and_damaged_bytes_are_refused() {
    assert!(to_png(b"GIF89a....").unwrap_err().contains("PNG and JPEG"));
    let mut damaged = sample_png();
    damaged.truncate(20);
    assert!(to_png(&damaged).is_err());
    assert!(to_png(&[0xFF, 0xD8, 0, 0]).is_err());
}

#[test]
fn an_error_becomes_its_text() {
    assert_eq!(text("bad bytes"), "bad bytes");
}
