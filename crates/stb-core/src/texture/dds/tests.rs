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
    let mut dxt3 = good.clone();
    dxt3[84..88].copy_from_slice(b"DXT3");
    dxt3[80..84].copy_from_slice(&4u32.to_le_bytes());
    assert_eq!(decode_dds(&dxt3), Err(DdsError::Unsupported));
    let mut bits = good.clone();
    bits[88..92].copy_from_slice(&24u32.to_le_bytes());
    assert_eq!(decode_dds(&bits), Err(DdsError::Unsupported));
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
    assert_eq!(chain_sizes(DdsFormat::Bgra8, 4, 2), (32, 44));
    assert_eq!(chain_sizes(DdsFormat::Bgra8, 1, 1), (4, 4));
    // BC1 8x8: 32 bytes, then 4x4, 2x2 and 1x1 at one block each.
    assert_eq!(chain_sizes(DdsFormat::Bc1, 8, 8), (32, 56));
}

#[test]
fn errors_describe_themselves() {
    // Each message names the problem.
    assert!(DdsError::BadHeader.to_string().contains("not a DDS"));
    assert!(DdsError::Unsupported.to_string().contains("DXT5"));
    assert!(
        DdsError::NotBlockAligned
            .to_string()
            .contains("multiples of 4")
    );
    assert!(DdsError::Truncated.to_string().contains("shorter"));
    assert!(DdsError::BadMipCount.to_string().contains("mip count"));
}

/// An 8x8 image with a soft gradient and alpha, which block compression keeps well.
fn gradient() -> Image {
    let rgba = (0..64u32)
        .flat_map(|i| {
            let (x, y) = ((i % 8) as u8, (i / 8) as u8);
            [x * 6, y * 6, 100, 255 - x * 20]
        })
        .collect();
    Image::new(8, 8, rgba).unwrap()
}

#[test]
fn block_formats_write_a_four_cc_header() {
    // DXT1 and DXT5 set the code flag, the linear size flag and the top level's size.
    for (format, code, size) in [(DdsFormat::Bc1, b"DXT1", 32), (DdsFormat::Bc3, b"DXT5", 64)] {
        let bytes = encode_dds_as(&gradient(), format).unwrap();
        assert_eq!(&bytes[84..88], code);
        assert_eq!(word(&bytes, 80), Some(PF_FOURCC));
        assert_eq!(
            word(&bytes, 8).unwrap() & FLAG_LINEAR_SIZE,
            FLAG_LINEAR_SIZE
        );
        assert_eq!(word(&bytes, 20), Some(size));
        assert_eq!(bytes.len(), DATA_START + chain_sizes(format, 8, 8).1);
    }
}

#[test]
fn every_format_round_trips_near_the_source() {
    // Decoding gives the size and mip count back, and pixels within block-compression error.
    for format in DdsFormat::ALL {
        let (image, mips) = decode_dds(&encode_dds_as(&gradient(), format).unwrap()).unwrap();
        assert_eq!((image.width(), image.height(), mips), (8, 8, 4));
        let worst = image
            .rgba()
            .iter()
            .zip(gradient().rgba())
            .enumerate()
            .filter(|(i, _)| format != DdsFormat::Bc1 || i % 4 != 3)
            .map(|(_, (a, b))| a.abs_diff(*b))
            .max()
            .unwrap();
        assert!(worst <= 12, "{format:?} worst {worst}");
    }
}

#[test]
fn block_formats_need_whole_blocks() {
    // A 4x2 top level cannot be block compressed, but is fine uncompressed.
    assert_eq!(
        encode_dds_as(&sample(), DdsFormat::Bc1),
        Err(DdsError::NotBlockAligned)
    );
    assert_eq!(
        encode_dds_as(&sample(), DdsFormat::Bgra8).unwrap(),
        encode_dds(&sample())
    );
    let tall = Image::new(4, 6, vec![0; 96]).unwrap();
    assert_eq!(
        encode_dds_as(&tall, DdsFormat::Bc3),
        Err(DdsError::NotBlockAligned)
    );
}

#[test]
fn file_size_matches_an_encoded_file() {
    // The estimate must equal the real encoder's output for every format.
    let image = Image::new(16, 16, vec![90; 16 * 16 * 4]).unwrap();
    for format in [DdsFormat::Bgra8, DdsFormat::Bc1, DdsFormat::Bc3] {
        let bytes = encode_dds_as(&image, format).unwrap();
        assert_eq!(dds_file_size(format, 16, 16), bytes.len(), "{format:?}");
    }
}
