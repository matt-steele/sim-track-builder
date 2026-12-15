//! Unit tests for PNG encoding.

use super::*;

/// A 3x2 image with distinct bytes.
fn sample() -> Image {
    Image::new(3, 2, (0..24).collect()).unwrap()
}

#[test]
fn starts_with_the_png_signature_and_round_trips() {
    // The eight-byte signature, then the same pixels back.
    let bytes = encode_png(&sample()).unwrap();
    assert_eq!(
        &bytes[..8],
        [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]
    );
    assert_eq!(decode_png(&bytes).unwrap(), sample());
}

#[test]
fn decoding_rejects_garbage_and_other_formats() {
    // Not a PNG at all, and a grey PNG (made by hand with the encoder), are both errors.
    assert!(decode_png(b"nope").is_err());
    let mut grey = Vec::new();
    let mut enc = png::Encoder::new(&mut grey, 1, 1);
    enc.set_color(png::ColorType::Grayscale);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().unwrap();
    writer.write_image_data(&[7]).unwrap();
    writer.finish().unwrap();
    let err = decode_png(&grey).unwrap_err();
    assert!(err.to_string().contains("8-bit RGBA"));
}
