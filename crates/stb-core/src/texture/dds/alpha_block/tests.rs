//! Unit tests for BC3 alpha blocks.

use super::*;

/// A block whose pixel `n` has alpha `f(n)`.
fn block(f: impl Fn(u8) -> u8) -> [[u8; 4]; BLOCK_PIXELS] {
    std::array::from_fn(|n| [0, 0, 0, f(n as u8)])
}

#[test]
fn flat_and_two_level_alpha_stay_exact() {
    // One value: equal ends. Two values: they are the ends, so nothing is rounded.
    assert_eq!(decode_alpha(&encode_alpha(&block(|_| 77))), [77; 16]);
    let two = block(|n| if n % 2 == 0 { 0 } else { 255 });
    let back = decode_alpha(&encode_alpha(&two));
    assert!(two.iter().zip(back).all(|(p, a)| p[3] == a));
}

#[test]
fn a_ramp_is_within_half_a_step() {
    // 16 values over 0..240 with 8 levels: each within half of 240 / 7.
    let ramp = block(|n| n * 16);
    for (p, a) in ramp.iter().zip(decode_alpha(&encode_alpha(&ramp))) {
        assert!(p[3].abs_diff(a) <= 18, "{} {a}", p[3]);
    }
}

#[test]
fn both_table_modes_have_their_values() {
    // Eight-value mode spaces six between the ends; six-value mode adds 0 and 255.
    assert_eq!(values(255, 0), [255, 0, 218, 182, 145, 109, 72, 36]);
    assert_eq!(values(0, 255), [0, 255, 51, 102, 153, 204, 0, 255]);
}

#[test]
fn the_encoder_writes_ends_high_first() {
    // Eight-value mode: the first byte is the larger end.
    let bytes = encode_alpha(&block(|n| 10 + n));
    assert_eq!((bytes[0], bytes[1]), (25, 10));
}
