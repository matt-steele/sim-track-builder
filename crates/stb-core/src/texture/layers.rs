//! Images for the multilayer recipe's other slots (T-165): plain fills for macro
//! colours, masks and neutral maps, a fine grain for detail layers, and normal maps
//! made from an image's brightness.
//!
//! Slice 1 of the texture work fills the macro and mask slots plainly, so an export
//! looks as before; slice 2 paints wear and colour drift into them.

use super::procedural::fractal;
use super::{Image, MAX_SIDE};

/// Bytes per pixel.
const RGBA: usize = 4;
/// Noise seed of the grain texture (after the procedural surfaces' 1 to 6).
const GRAIN_SEED: u32 = 7;
/// The grain's lightest and darkest values, 0 to 255: near white, so as a detail
/// layer it only roughens the colour it multiplies.
const GRAIN_LIGHT: f32 = 255.0;
/// Darkest grain value.
const GRAIN_DARK: f32 = 205.0;
/// Byte value of a flat normal's X and Y (0 in -1..1), and of its Z (+1).
const NORMAL_ZERO: u8 = 128;
/// A flat tangent-space normal, as bytes.
pub const FLAT_NORMAL: [u8; 4] = [NORMAL_ZERO, NORMAL_ZERO, u8::MAX, u8::MAX];
/// Rec. 709 luma weights, for brightness as height.
const LUMA: [f32; 3] = [0.2126, 0.7152, 0.0722];
/// Largest byte value as a float.
const MAX_BYTE: f32 = 255.0;

/// A `side` by `side` image filled with `rgba` (side clamped to 1 to [`MAX_SIDE`]).
///
/// # Panics
///
/// Never: the side is clamped, so the data always fits.
#[must_use]
pub fn flat(side: u32, rgba: [u8; 4]) -> Image {
    let side = side.clamp(1, MAX_SIDE);
    let data = rgba.repeat((side * side) as usize);
    // The side is clamped above, so dimensions and data always match.
    Image::new(side, side, data).expect("clamped flat image is valid")
}

/// A tileable, near-white fine grain, `side` pixels square, for detail layers.
///
/// # Panics
///
/// Never: the side is clamped, so the data always fits.
#[must_use]
pub fn grain(side: u32) -> Image {
    // Fractal noise mapped between the dark and light greys, fully opaque.
    let side = side.clamp(1, MAX_SIDE);
    let mut data = Vec::with_capacity((side * side) as usize * RGBA);
    for y in 0..side {
        for x in 0..side {
            let n = fractal(x as f32 / side as f32, y as f32 / side as f32, GRAIN_SEED);
            let grey = (GRAIN_DARK + n * (GRAIN_LIGHT - GRAIN_DARK)).round() as u8;
            data.extend([grey, grey, grey, u8::MAX]);
        }
    }
    // The side is clamped above, so dimensions and data always match.
    Image::new(side, side, data).expect("clamped grain image is valid")
}

/// Brightness of each pixel of `image`, 0 to 1.
fn heights(image: &Image) -> Vec<f32> {
    image
        .rgba()
        .chunks_exact(RGBA)
        .map(|p| (0..3).map(|c| f32::from(p[c]) * LUMA[c]).sum::<f32>() / MAX_BYTE)
        .collect()
}

/// A tangent-space normal map from `image`'s brightness as height: the slope
/// across one pixel (wrapping at the edges, so a tileable image gives a tileable
/// map) times `strength`. X follows the image's U and Y its V; Z points out.
///
/// # Panics
///
/// Never: the map is the source's size.
#[must_use]
pub fn normal_map(image: &Image, strength: f32) -> Image {
    // Step 1: heights, and a lookup that wraps round the edges.
    let (w, h) = (image.width() as usize, image.height() as usize);
    let height = heights(image);
    let at = |x: usize, y: usize| height[(y % h) * w + (x % w)];
    // Step 2: central differences give the slope; the normal leans against it.
    let mut data = Vec::with_capacity(w * h * RGBA);
    for y in 0..h {
        for x in 0..w {
            let dx = (at(x + 1, y) - at(x + w - 1, y)) * strength;
            let dy = (at(x, y + 1) - at(x, y + h - 1)) * strength;
            let len = (dx * dx + dy * dy + 1.0).sqrt();
            let pack = |v: f32| ((v / len * 0.5 + 0.5) * MAX_BYTE).round() as u8;
            data.extend([pack(-dx), pack(-dy), pack(1.0), u8::MAX]);
        }
    }
    // Same size as the source, so the data always fits.
    Image::new(image.width(), image.height(), data).expect("normal map matches its source")
}

/// `image` with every pixel's alpha set to `alpha`.
///
/// # Panics
///
/// Never: the result is the source's size.
#[must_use]
pub fn with_alpha(image: &Image, alpha: u8) -> Image {
    let data = image
        .rgba()
        .chunks_exact(RGBA)
        .flat_map(|p| [p[0], p[1], p[2], alpha])
        .collect();
    // Same size and layout as the source.
    Image::new(image.width(), image.height(), data).expect("same size as the source")
}

#[cfg(test)]
mod tests;
