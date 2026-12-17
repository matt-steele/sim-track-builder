//! Detail textures that add texture to a photo's colour without changing it (T-241).
//!
//! The land's multilayer material multiplies the base colour by the detail. The library's
//! scans carry their own colour (a brown dirt, a green lawn), which would tint the
//! photo a second time, so over a site photo the details are [`neutral`]: the scan's
//! brightness pattern only, near white like the plain grain, with its contrast kept.

use super::{Image, MAX_SIDE};

/// Bytes per pixel.
const RGBA: usize = 4;
/// Rec. 709 luma weights.
const LUMA: [f32; 3] = [0.2126, 0.7152, 0.0722];
/// The average value of a neutral detail, 0 to 255: the plain grain's average (near
/// white), so a photo keeps about 90% of its brightness under any class.
pub const NEUTRAL_MEAN: f32 = 230.0;
/// How much of the scan's brightness variation is kept, 0 to 1: the scans are loud
/// beside the photo's own subtle colour.
const NEUTRAL_CONTRAST: f32 = 0.6;
/// Largest byte value as a float.
const MAX_BYTE: f32 = 255.0;

/// `image`'s brightness as a grey detail whose average is [`NEUTRAL_MEAN`], with
/// [`NEUTRAL_CONTRAST`] of its variation about that mean (never above white); opaque.
///
/// # Panics
///
/// Never: the result is the source's size, which is already a valid image size.
#[must_use]
pub fn neutral(image: &Image) -> Image {
    // Step 1: each pixel's luma, and their mean.
    let lumas: Vec<f32> = image
        .rgba()
        .chunks_exact(RGBA)
        .map(|p| (0..3).map(|c| f32::from(p[c]) * LUMA[c]).sum())
        .collect();
    let mean = (lumas.iter().sum::<f32>() / lumas.len().max(1) as f32).max(1.0);
    // Step 2: the variation about the mean, scaled to the grey's own mean and contrast.
    // The scale is relative, so a dark scan and a bright one give the same detail.
    let data = lumas
        .iter()
        .flat_map(|&l| {
            let relative = (l - mean) / mean;
            let grey = (NEUTRAL_MEAN * (1.0 + NEUTRAL_CONTRAST * relative))
                .clamp(0.0, MAX_BYTE)
                .round() as u8;
            [grey, grey, grey, u8::MAX]
        })
        .collect();
    debug_assert!(image.width() <= MAX_SIDE);
    Image::new(image.width(), image.height(), data).expect("same size as the source")
}

#[cfg(test)]
mod tests;
