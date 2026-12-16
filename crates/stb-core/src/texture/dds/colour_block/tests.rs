//! Unit tests for BC1 colour blocks.

use super::*;

/// A block whose pixel `n` is `f(n)` with full alpha.
fn block(f: impl Fn(u8) -> [u8; 3]) -> [[u8; 4]; BLOCK_PIXELS] {
    std::array::from_fn(|n| {
        let c = f(n as u8);
        [c[0], c[1], c[2], u8::MAX]
    })
}

#[test]
fn rgb565_packs_and_unpacks_the_extremes() {
    // White and black survive; the high bits are copied into the low ones
    // (0x8410 is the top bit of each channel: 16, 32 and 16).
    assert_eq!(pack_565([255.0; 3]), 0xffff);
    assert_eq!(pack_565([0.0; 3]), 0);
    assert_eq!(unpack_565(0xffff), [255; 3]);
    assert_eq!(unpack_565(0x8410), [132, 130, 132]);
}

#[test]
fn a_flat_block_is_one_colour() {
    // Equal ends and every index 0; it decodes to the nearest 565 colour.
    let flat = block(|_| [200, 100, 50]);
    let bytes = encode_colour(&flat);
    assert_eq!(bytes[..2], bytes[2..4]);
    assert_eq!(bytes[4..], [0; 4]);
    for p in decode_colour(&bytes, false) {
        assert!(p[0].abs_diff(200) <= 4 && p[1].abs_diff(100) <= 2 && p[2].abs_diff(50) <= 4);
        assert_eq!(p[3], 255);
    }
}

#[test]
fn a_ramp_keeps_its_steps() {
    // A grey ramp 0..240 in steps of 16 decodes within one palette step, in four-colour mode.
    let ramp = block(|n| [n * 16; 3]);
    let bytes = encode_colour(&ramp);
    assert!(u16::from_le_bytes([bytes[0], bytes[1]]) > u16::from_le_bytes([bytes[2], bytes[3]]));
    for (a, b) in ramp.iter().zip(decode_colour(&bytes, false)) {
        assert!(a[0].abs_diff(b[0]) <= 40, "{a:?} {b:?}");
    }
    // A gentle ramp where red and green move against each other stays close (a
    // grey start vector for the axis search once missed this direction).
    let gentle = block(|n| [n * 4, 200 - n * 4, 128]);
    let back = decode_colour(&encode_colour(&gentle), false);
    for (a, b) in gentle.iter().zip(back) {
        for c in 0..3 {
            assert!(a[c].abs_diff(b[c]) <= 12, "{a:?} {b:?}");
        }
    }
}

#[test]
fn principal_axis_follows_the_spread() {
    // A red-only ramp varies along red; a flat block has no axis.
    let pixels: [Rgb; BLOCK_PIXELS] = std::array::from_fn(|n| [n as f32 * 10.0, 50.0, 50.0]);
    let axis = principal_axis(&pixels, [75.0, 50.0, 50.0]).unwrap();
    assert!(axis[0].abs() > 0.99);
    assert_eq!(principal_axis(&[[9.0; 3]; BLOCK_PIXELS], [9.0; 3]), None);
}

#[test]
fn palette_spaces_the_middle_colours_in_thirds() {
    // White to black: 255, 0, 170, 85.
    let p = palette(0xffff, 0);
    assert_eq!(
        [p[0][0], p[1][0], p[2][0], p[3][0]],
        [255.0, 0.0, 170.0, 85.0]
    );
}

#[test]
fn three_colour_mode_decodes_with_transparent_black() {
    // First end not greater: index 2 is the midpoint and index 3 transparent black.
    let mut bytes = [0u8; 8];
    bytes[2..4].copy_from_slice(&0xffffu16.to_le_bytes());
    bytes[4] = 0b11_10_01_00;
    let px = decode_colour(&bytes, false);
    assert_eq!(px[0], [0, 0, 0, 255]);
    assert_eq!(px[1], [255, 255, 255, 255]);
    assert_eq!(px[2], [127, 127, 127, 255]);
    assert_eq!(px[3], [0, 0, 0, 0]);
}

#[test]
fn bc3_colour_halves_are_always_four_colour() {
    // The same ends as above, read as a BC3 colour half: index 2 and 3 are thirds.
    let mut bytes = [0u8; 8];
    bytes[2..4].copy_from_slice(&0xffffu16.to_le_bytes());
    bytes[4] = 0b11_10_01_00;
    let px = decode_colour(&bytes, true);
    assert_eq!(px[2], [85, 85, 85, 255]);
    assert_eq!(px[3], [170, 170, 170, 255]);
}
