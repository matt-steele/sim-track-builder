//! Unit tests for the DDS pixel formats.

use super::*;

/// A 4x4 gradient with varying alpha, so every channel matters.
fn block() -> Vec<u8> {
    (0..16u8)
        .flat_map(|i| [i * 4, 200 - i * 4, 128, 100 + i * 4])
        .collect()
}

#[test]
fn four_cc_round_trips_for_block_formats() {
    // The block formats name themselves and are found again; BGRA has no code.
    assert_eq!(DdsFormat::Bgra8.four_cc(), None);
    assert_eq!(DdsFormat::from_four_cc(b"DXT1"), Some(DdsFormat::Bc1));
    assert_eq!(DdsFormat::from_four_cc(b"DXT5"), Some(DdsFormat::Bc3));
    assert_eq!(DdsFormat::from_four_cc(b"DXT3"), None);
}

#[test]
fn level_sizes_follow_the_block_layout() {
    // 8x8: 256 bytes uncompressed, 4 blocks of 8 (BC1) or 16 (BC3); a 1x1 mip is one block.
    assert_eq!(DdsFormat::Bgra8.level_size(8, 8), 256);
    assert_eq!(DdsFormat::Bc1.level_size(8, 8), 32);
    assert_eq!(DdsFormat::Bc3.level_size(8, 8), 64);
    assert_eq!(DdsFormat::Bc1.level_size(1, 1), 8);
}

#[test]
fn pitch_is_row_bytes_or_top_level_size() {
    // Uncompressed: 4 bytes a pixel across; compressed: the whole level.
    assert_eq!(DdsFormat::Bgra8.pitch_or_linear_size(8, 4), 32);
    assert_eq!(DdsFormat::Bc3.pitch_or_linear_size(8, 4), 32);
}

/// Mean and largest difference per colour channel between two RGBA buffers,
/// and the largest alpha difference.
fn errors(a: &[u8], b: &[u8]) -> (f64, u8, u8) {
    let colour: Vec<u8> = a
        .iter()
        .zip(b)
        .enumerate()
        .filter(|(i, _)| i % 4 != 3)
        .map(|(_, (x, y))| x.abs_diff(*y))
        .collect();
    let alpha = a
        .iter()
        .zip(b)
        .skip(3)
        .step_by(4)
        .map(|(x, y)| x.abs_diff(*y));
    let mean = colour.iter().map(|&d| f64::from(d)).sum::<f64>() / colour.len() as f64;
    (mean, *colour.iter().max().unwrap(), alpha.max().unwrap())
}

#[test]
fn levels_round_trip_close_to_the_source() {
    // BGRA is exact. The block formats keep a smooth block close on
    // average, and BC3 keeps alpha within a step of its 8 levels.
    let src = block();
    assert_eq!(
        DdsFormat::Bgra8.decode_level(&DdsFormat::Bgra8.encode_level(&src, 4, 4), 4, 4),
        src
    );
    for format in [DdsFormat::Bc1, DdsFormat::Bc3] {
        let packed = format.encode_level(&src, 4, 4);
        assert_eq!(packed.len(), format.level_size(4, 4));
        let back = format.decode_level(&packed, 4, 4);
        let (mean, worst, _) = errors(&src, &back);
        assert!(
            mean <= 8.0 && worst <= 32,
            "{format:?} mean {mean} worst {worst}"
        );
    }
    // BC1 drops alpha (reads opaque); BC3 keeps it.
    let bc1 = DdsFormat::Bc1.decode_level(&DdsFormat::Bc1.encode_level(&src, 4, 4), 4, 4);
    assert!(bc1.iter().skip(3).step_by(4).all(|&a| a == u8::MAX));
    let bc3 = DdsFormat::Bc3.decode_level(&DdsFormat::Bc3.encode_level(&src, 4, 4), 4, 4);
    assert!(errors(&src, &bc3).2 <= 8);
}

#[test]
fn only_block_formats_use_blocks() {
    // The uncompressed format has no block rule; the side is 4.
    assert!(!DdsFormat::Bgra8.is_block_compressed());
    assert!(DdsFormat::ALL[1..].iter().all(|f| f.is_block_compressed()));
    assert_eq!(DdsFormat::block_side(), 4);
}

#[test]
fn partial_blocks_round_trip_at_odd_sizes() {
    // A 12x4 image halves to 6x2 and 3x1: blocks hang over the edge and are cut back.
    let pixel = |i: usize| [(i * 4) as u8, 120, (200 - i * 3) as u8, 255];
    for (w, h) in [(12u32, 4u32), (6, 2), (3, 1), (1, 1)] {
        let src: Vec<u8> = (0..(w * h) as usize).flat_map(pixel).collect();
        for format in [DdsFormat::Bc1, DdsFormat::Bc3] {
            let packed = format.encode_level(&src, w, h);
            assert_eq!(packed.len(), format.level_size(w, h));
            let back = format.decode_level(&packed, w, h);
            assert_eq!(back.len(), src.len());
            let (mean, _, alpha) = errors(&src, &back);
            assert!(mean <= 6.0 && alpha == 0, "{format:?} {w}x{h} mean {mean}");
        }
    }
}

#[test]
fn runs_of_one_colour_encode_as_the_block_does_alone() {
    // An 8x4 image: a solid block, then a noisy one, then (in a second row) the solid
    // colour again: each solid block is the lone block's encoding, in both formats.
    let solid = [200, 120, 40, 255];
    let mut rgba = Vec::new();
    for y in 0..8 {
        for x in 0..8 {
            let noisy = x >= 4 && y < 4;
            let p = if noisy {
                [(x * 30) as u8, (y * 50) as u8, 9, 128]
            } else {
                solid
            };
            rgba.extend(p);
        }
    }
    for format in [DdsFormat::Bc1, DdsFormat::Bc3] {
        let lone = format.encode_level(&solid.repeat(16), 4, 4);
        let level = format.encode_level(&rgba, 8, 8);
        let size = lone.len();
        for block in [0, 2, 3] {
            assert_eq!(
                &level[block * size..(block + 1) * size],
                lone.as_slice(),
                "{format:?}"
            );
        }
        assert_ne!(&level[size..2 * size], lone.as_slice());
    }
    assert_eq!(solid_colour(&[solid; 16]), Some(solid));
}
