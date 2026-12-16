//! Unit tests for decoding a photo's pixels. The fixtures are 16 by 8 pixel images
//! made for these tests: red on the left half, blue on the right.

use super::*;

/// A red and blue JPEG.
const TWO_TONE_JPEG: &[u8] = include_bytes!("fixtures/two_tone.jpg");
/// The same picture as a grey JPEG.
const GREY_JPEG: &[u8] = include_bytes!("fixtures/grey.jpg");
/// The same picture as an RGB PNG.
const TWO_TONE_PNG: &[u8] = include_bytes!("fixtures/two_tone.png");
/// The same picture as a grey PNG.
const GREY_PNG: &[u8] = include_bytes!("fixtures/grey.png");

/// The RGBA of the pixel at (`x`, `y`).
fn pixel(image: &Image, x: usize, y: usize) -> [u8; 4] {
    let at = (y * image.width() as usize + x) * 4;
    image.rgba()[at..at + 4].try_into().unwrap()
}

/// Whether `got` is within `slack` of `want` on each of red, green and blue.
fn near(got: [u8; 4], want: [u8; 3], slack: i32) -> bool {
    (0..3).all(|c| (i32::from(got[c]) - i32::from(want[c])).abs() <= slack)
}

#[test]
fn a_jpeg_decodes_to_its_colours() {
    let image = decode_image("image/jpeg", TWO_TONE_JPEG).unwrap();
    assert_eq!((image.width(), image.height()), (16, 8));
    assert!(near(pixel(&image, 2, 4), [200, 40, 40], 12));
    assert!(near(pixel(&image, 13, 4), [30, 60, 220], 12));
    assert_eq!(pixel(&image, 2, 4)[3], u8::MAX);
}

#[test]
fn a_grey_jpeg_fills_all_three_channels() {
    let image = decode_image("image/jpeg", GREY_JPEG).unwrap();
    let p = pixel(&image, 3, 3);
    assert!(p[0] == p[1] && p[1] == p[2]);
    assert_eq!(p[3], u8::MAX);
}

#[test]
fn a_png_decodes_exactly() {
    let image = decode_image("image/png", TWO_TONE_PNG).unwrap();
    assert_eq!((image.width(), image.height()), (16, 8));
    assert_eq!(pixel(&image, 2, 4), [200, 40, 40, 255]);
    assert_eq!(pixel(&image, 13, 4), [30, 60, 220, 255]);
}

#[test]
fn a_grey_png_is_widened() {
    let image = decode_image("image/png", GREY_PNG).unwrap();
    let p = pixel(&image, 3, 3);
    assert!(p[0] == p[1] && p[1] == p[2]);
}

#[test]
fn another_type_is_refused() {
    assert_eq!(
        decode_image("image/webp", &[1, 2]),
        Err(PhotoError::UnsupportedImage("image/webp".into()))
    );
}

#[test]
fn damaged_bytes_are_refused() {
    for kind in ["image/jpeg", "image/png"] {
        assert!(matches!(
            decode_image(kind, &[1, 2, 3, 4]),
            Err(PhotoError::Undecodable(_))
        ));
    }
}

#[test]
fn an_odd_pixel_layout_is_refused() {
    // Five bytes a pixel is none of the layouts; nothing is read.
    assert_eq!(to_rgba(&[1, 2, 3, 4, 5], 5), None);
    assert_eq!(to_rgba(&[9, 8], 2), Some(vec![9, 9, 9, 8]));
    assert_eq!(expand_pixel(&[1, 2, 3, 4]), Some([1, 2, 3, 4]));
    assert_eq!(to_rgba(&[], 0), Some(vec![]));
}

#[test]
fn undecodable_names_its_reason() {
    assert_eq!(
        undecodable("why"),
        PhotoError::Undecodable("why".to_owned())
    );
}

/// A tiny JPEG whose header claims 16,000 by 16,000 pixels.
const FORGED_JPEG: &[u8] = include_bytes!("fixtures/forged_huge.jpg");
/// A tiny PNG whose header claims 60,000 by 60,000 pixels.
const FORGED_PNG: &[u8] = include_bytes!("fixtures/forged_huge.png");

#[test]
fn a_forged_huge_header_is_refused_before_anything_is_allocated() {
    for (kind, bytes) in [("image/jpeg", FORGED_JPEG), ("image/png", FORGED_PNG)] {
        let error = decode_image(kind, bytes).unwrap_err();
        assert!(
            error.to_string().contains("outside 1 to"),
            "{kind}: {error}"
        );
    }
}

#[test]
fn the_size_check_accepts_the_limit_and_refuses_beyond_it() {
    assert!(check_size(MAX_DECODE_SIDE, 1).is_ok());
    assert!(check_size(MAX_DECODE_SIDE + 1, 1).is_err());
    assert!(check_size(1, MAX_DECODE_SIDE + 1).is_err());
    assert!(check_size(0, 5).is_err());
}
