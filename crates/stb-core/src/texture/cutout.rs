//! Mip chains for alpha-tested (cutout) textures such as the tree cards.
//!
//! A plain box-filtered chain lets clear texels dilute the solid ones, so at a
//! distance a crown's alpha falls below the shader's cut-off and the tree shimmers,
//! while the soft edge band drifts above it and draws a speckled fringe against the
//! sky. This chain keeps each level's cut-off coverage equal to the top level's and
//! averages colour weighted by alpha, so clear texels never tint the leaves.

use super::dds::{DdsError, DdsFormat, encode_chain};
use super::image::Image;

/// Largest factor a level's alpha may be raised by to hold its coverage.
const MAX_ALPHA_GAIN: f32 = 16.0;
/// Bisection steps when searching for the gain.
const GAIN_STEPS: u32 = 12;
/// Full alpha, as a float.
const OPAQUE: f32 = 255.0;

/// Share of `image`'s pixels whose alpha, times `gain`, passes `cutoff` (0 to 255).
fn coverage(image: &Image, gain: f32, cutoff: f32) -> f32 {
    // Step 1: count the passing pixels, then divide by all of them.
    let pass = image
        .rgba()
        .chunks_exact(4)
        .filter(|p| f32::from(p[3]) * gain >= cutoff)
        .count();
    pass as f32 / (image.rgba().len() / 4).max(1) as f32
}

/// The smallest alpha gain at which `level` covers at least `target` of its pixels.
fn gain_for(level: &Image, target: f32, cutoff: f32) -> f32 {
    // Bisect between no gain and the largest allowed.
    let (mut low, mut high) = (1.0_f32, MAX_ALPHA_GAIN);
    if coverage(level, low, cutoff) >= target {
        return low;
    }
    for _ in 0..GAIN_STEPS {
        let mid = 0.5 * (low + high);
        if coverage(level, mid, cutoff) >= target {
            high = mid;
        } else {
            low = mid;
        }
    }
    high
}

/// Half-size copy of `image` with colour averaged weighted by alpha (so clear
/// texels add nothing) and alpha averaged plainly.
fn half_weighted(image: &Image) -> Image {
    let (out_w, out_h) = ((image.width() / 2).max(1), (image.height() / 2).max(1));
    let mut out = Vec::with_capacity((out_w * out_h * 4) as usize);
    let at = |col: u32, row: u32| {
        let (col, row) = (col.min(image.width() - 1), row.min(image.height() - 1));
        let i = ((row * image.width() + col) * 4) as usize;
        &image.rgba()[i..i + 4]
    };
    for row in 0..out_h {
        for col in 0..out_w {
            // Step 1: the four source pixels under this one.
            let block = [
                at(2 * col, 2 * row),
                at(2 * col + 1, 2 * row),
                at(2 * col, 2 * row + 1),
                at(2 * col + 1, 2 * row + 1),
            ];
            // Step 2: colour weighted by alpha (plain when all four are clear).
            let weight: f32 = block.iter().map(|p| f32::from(p[3])).sum();
            for channel in 0..3 {
                let sum: f32 = block
                    .iter()
                    .map(|p| {
                        f32::from(p[channel]) * if weight > 0.0 { f32::from(p[3]) } else { 1.0 }
                    })
                    .sum();
                let div = if weight > 0.0 { weight } else { 4.0 };
                out.push((sum / div).round() as u8);
            }
            out.push((weight / 4.0).round() as u8);
        }
    }
    Image::new(out_w, out_h, out).expect("a half-size image is valid")
}

/// Mip chain of `image` (full size first) that holds the share of pixels passing
/// `cutoff` (0 to 255) the same at every level.
///
/// # Panics
///
/// Never: every level is rebuilt at its own size, so its data always fits.
#[must_use]
pub fn cutout_mips(image: &Image, cutoff: f32) -> Vec<Image> {
    let target = coverage(image, 1.0, cutoff);
    let mut chain = vec![image.clone()];
    while chain
        .last()
        .is_some_and(|m| m.width() > 1 || m.height() > 1)
    {
        // Step 1: halve, then lift alpha until the coverage matches the top level.
        let mut next = half_weighted(&chain[chain.len() - 1]);
        let gain = gain_for(&next, target, cutoff);
        let mut rgba = next.rgba().to_vec();
        for p in rgba.chunks_exact_mut(4) {
            p[3] = (f32::from(p[3]) * gain).min(OPAQUE).round() as u8;
        }
        next = Image::new(next.width(), next.height(), rgba).expect("same size");
        chain.push(next);
    }
    chain
}

/// Encodes `image` as a DDS in `format` with a [`cutout_mips`] chain.
///
/// # Errors
/// [`DdsError::NotBlockAligned`] when `format` is block compressed and a side of
/// `image` is not a multiple of 4.
pub fn encode_dds_cutout(
    image: &Image,
    format: DdsFormat,
    cutoff: f32,
) -> Result<Vec<u8>, DdsError> {
    // Step 1: whole blocks on the top level.
    let block = DdsFormat::block_side();
    if format.is_block_compressed()
        && (!image.width().is_multiple_of(block) || !image.height().is_multiple_of(block))
    {
        return Err(DdsError::NotBlockAligned);
    }
    // Step 2: pack the coverage-keeping chain.
    Ok(encode_chain(&cutout_mips(image, cutoff), format))
}

#[cfg(test)]
mod tests;
