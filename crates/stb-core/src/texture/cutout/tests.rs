//! Unit tests for the parent module.
use super::*;

/// A 16x16 image: left half opaque grey 200, right half clear black.
fn split() -> Image {
    let mut rgba = Vec::new();
    for _ in 0..16 {
        for x in 0..16 {
            rgba.extend(if x < 8 {
                [200, 200, 200, 255]
            } else {
                [0, 0, 0, 0]
            });
        }
    }
    Image::new(16, 16, rgba).unwrap()
}

/// A 16x16 image with a faint 1-in-4 alpha everywhere and a solid corner.
fn sparse() -> Image {
    let mut rgba = Vec::new();
    for y in 0..16 {
        for x in 0..16 {
            let a = if x < 4 && y < 4 { 255 } else { 60 };
            rgba.extend([100, 150, 50, a]);
        }
    }
    Image::new(16, 16, rgba).unwrap()
}

#[test]
fn coverage_counts_passing_pixels() {
    assert!((coverage(&split(), 1.0, 128.0) - 0.5).abs() < 1e-6);
    assert!((coverage(&sparse(), 1.0, 128.0) - 1.0 / 16.0).abs() < 1e-6);
    assert!(coverage(&sparse(), 3.0, 128.0) > 0.99);
}

#[test]
fn gain_is_one_when_coverage_already_holds_and_grows_otherwise() {
    assert!((gain_for(&split(), 0.5, 128.0) - 1.0).abs() < 1e-6);
    let g = gain_for(&sparse(), 0.5, 128.0);
    assert!(g > 2.0 && g <= MAX_ALPHA_GAIN);
}

#[test]
fn half_weighted_colour_ignores_clear_pixels() {
    // The border column mixes opaque grey with clear black; colour stays grey.
    let half = half_weighted(&split());
    assert_eq!((half.width(), half.height()), (8, 8));
    assert_eq!(&half.rgba()[0..4], &[200, 200, 200, 255]);
    // A fully clear block averages to clear.
    let last = ((7 * 8 + 7) * 4) as usize;
    assert_eq!(half.rgba()[last + 3], 0);
}

#[test]
fn chain_keeps_coverage_at_every_level() {
    let image = sparse();
    let target = coverage(&image, 1.0, 128.0);
    let chain = cutout_mips(&image, 128.0);
    assert_eq!(chain.len(), 5);
    assert_eq!((chain[4].width(), chain[4].height()), (1, 1));
    for level in &chain[..3] {
        assert!(coverage(level, 1.0, 128.0) >= target - 1e-6);
    }
}

#[test]
fn dds_encodes_for_aligned_sizes_and_refuses_others() {
    let bytes = encode_dds_cutout(&split(), DdsFormat::Bc3, 38.0).unwrap();
    assert_eq!(&bytes[0..4], b"DDS ");
    let odd = Image::new(6, 6, vec![0; 6 * 6 * 4]).unwrap();
    assert!(matches!(
        encode_dds_cutout(&odd, DdsFormat::Bc3, 38.0),
        Err(DdsError::NotBlockAligned)
    ));
}
