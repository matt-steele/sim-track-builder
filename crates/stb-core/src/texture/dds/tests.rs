//! Unit tests for the DDS encoder and decoder.

use super::*;

/// A 4x2 image with distinct bytes so channel swaps show up.
fn sample() -> Image {
    Image::new(4, 2, (0..32).collect()).unwrap()
}

#[test]
fn header_matches_the_dds_layout() {
    // Magic, header size, dimensions, mip count and the BGRA masks sit at their known offsets.
    let bytes = encode_dds(&sample());
    assert_eq!(&bytes[..4], b"DDS ");
    assert_eq!(word(&bytes, 4), Some(124));
    assert_eq!((word(&bytes, 12), word(&bytes, 16)), (Some(2), Some(4)));
    assert_eq!(word(&bytes, 28), Some(3));
    assert_eq!(word(&bytes, 76), Some(32));
    assert_eq!(word(&bytes, 92), Some(0x00ff_0000));
    assert_eq!(word(&bytes, 108), Some(0x40_1008));
    assert_eq!(bytes.len(), 128 + (8 + 2 + 1) * 4);
}

#[test]
fn pixels_are_stored_bgra() {
    // The first pixel's R, G, B, A of 0, 1, 2, 3 is written 2, 1, 0, 3.
    let bytes = encode_dds(&sample());
    assert_eq!(&bytes[128..132], [2, 1, 0, 3]);
}

#[test]
fn round_trips_the_top_level() {
    // Decoding gives back the image and the number of mip levels.
    let (image, mips) = decode_dds(&encode_dds(&sample())).unwrap();
    assert_eq!(image, sample());
    assert_eq!(mips, 3);
}

#[test]
fn a_single_pixel_has_one_mip() {
    // 1x1 needs no chain beyond itself.
    let one = Image::new(1, 1, vec![1, 2, 3, 4]).unwrap();
    assert_eq!(decode_dds(&encode_dds(&one)).unwrap().1, 1);
}

#[test]
fn rejects_bad_files() {
    // Wrong magic, cut-off header, other pixel formats and short data each give their own error.
    let good = encode_dds(&sample());
    assert_eq!(decode_dds(b"nope"), Err(DdsError::BadHeader));
    assert_eq!(decode_dds(&good[..60]), Err(DdsError::BadHeader));
    let mut dxt = good.clone();
    dxt[80..84].copy_from_slice(b"DXT1");
    dxt[80 - 4..80].copy_from_slice(&4u32.to_le_bytes());
    assert_eq!(decode_dds(&dxt), Err(DdsError::Unsupported));
    assert_eq!(decode_dds(&good[..130]), Err(DdsError::Truncated));
    let mut huge = good.clone();
    huge[12..20].copy_from_slice(&[0xff; 8]);
    assert_eq!(decode_dds(&huge), Err(DdsError::BadHeader));
    let mut mips = good.clone();
    mips[28..32].copy_from_slice(&12u32.to_le_bytes());
    assert_eq!(decode_dds(&mips), Err(DdsError::BadMipCount));
    let mut zero = good;
    zero[12..16].copy_from_slice(&0u32.to_le_bytes());
    assert_eq!(decode_dds(&zero), Err(DdsError::BadHeader));
}

#[test]
fn chain_sizes_sum_every_level() {
    // 4x2: 32 + 8 (2x1) + 4 (1x1) bytes; 1x1 is just itself.
    assert_eq!(chain_sizes(4, 2), (32, 44));
    assert_eq!(chain_sizes(1, 1), (4, 4));
}

#[test]
fn errors_describe_themselves() {
    // Each message names the problem.
    assert!(DdsError::BadHeader.to_string().contains("not a DDS"));
    assert!(DdsError::Unsupported.to_string().contains("BGRA"));
    assert!(DdsError::Truncated.to_string().contains("shorter"));
    assert!(DdsError::BadMipCount.to_string().contains("mip count"));
}
