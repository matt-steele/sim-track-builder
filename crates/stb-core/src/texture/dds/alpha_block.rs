//! One BC3 alpha block: 4x4 alpha values as two end values and a 3-bit index per
//! pixel picking one of eight values between them.
//!
//! The encoder uses the eight-value mode (first end greater), with the block's
//! own lowest and highest alpha as the ends, so a flat or two-level alpha stays
//! exact. The decoder reads both modes.

use super::colour_block::BLOCK_PIXELS;

/// Bytes of an encoded alpha block.
pub const ALPHA_BLOCK_BYTES: usize = 8;
/// Interpolation steps between the ends in eight-value mode.
const STEPS_8: u16 = 7;
/// Interpolation steps between the ends in six-value mode.
const STEPS_6: u16 = 5;
/// Bits per pixel index.
const INDEX_BITS: usize = 3;

/// The eight values the ends `a` and `b` select: eight-value mode when `a > b`,
/// otherwise six values plus 0 and 255.
fn values(a: u8, b: u8) -> [u8; 8] {
    // Index 0 is a and 1 is b; the rest are evenly spaced between them.
    let (wa, wb) = (u16::from(a), u16::from(b));
    let lerp = |i: u16, steps: u16| ((wa * (steps - i) + wb * i) / steps) as u8;
    if a > b {
        std::array::from_fn(|n| match n {
            0 => a,
            1 => b,
            _ => lerp(n as u16 - 1, STEPS_8),
        })
    } else {
        std::array::from_fn(|n| match n {
            0 => a,
            1 => b,
            6 => 0,
            7 => u8::MAX,
            _ => lerp(n as u16 - 1, STEPS_6),
        })
    }
}

/// Encodes the alpha of 16 RGBA pixels as one alpha block.
#[must_use]
pub fn encode_alpha(rgba: &[[u8; 4]; BLOCK_PIXELS]) -> [u8; ALPHA_BLOCK_BYTES] {
    // Step 1: the ends are the block's highest and lowest alpha.
    let alpha = rgba.map(|p| p[3]);
    let (hi, lo) = (
        alpha.iter().copied().max().unwrap_or(u8::MAX),
        alpha.iter().copied().min().unwrap_or(u8::MAX),
    );
    // Step 2: equal ends are a flat block (index 0 everywhere); otherwise the nearest value.
    let mut bits = 0u64;
    if hi > lo {
        let table = values(hi, lo);
        for (n, &a) in alpha.iter().enumerate() {
            let best = (0..8).min_by_key(|&i| table[i].abs_diff(a)).unwrap_or(0);
            bits |= (best as u64) << (INDEX_BITS * n);
        }
    }
    // Step 3: two end bytes, then 48 bits of indices.
    let mut out = [0; ALPHA_BLOCK_BYTES];
    out[0] = hi;
    out[1] = lo;
    out[2..].copy_from_slice(&bits.to_le_bytes()[..6]);
    out
}

/// Decodes one alpha block into 16 alpha values.
#[must_use]
pub fn decode_alpha(block: &[u8]) -> [u8; BLOCK_PIXELS] {
    // The two ends pick the table; each pixel's 3-bit index picks its value.
    let table = values(block[0], block[1]);
    let mut raw = [0u8; 8];
    raw[..6].copy_from_slice(&block[2..ALPHA_BLOCK_BYTES]);
    let bits = u64::from_le_bytes(raw);
    std::array::from_fn(|n| table[((bits >> (INDEX_BITS * n)) & 0b111) as usize])
}

#[cfg(test)]
mod tests;
