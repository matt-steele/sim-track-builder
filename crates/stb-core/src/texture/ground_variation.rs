//! Hiding the repeat of ground textures (T-235).
//!
//! The land's detail texture repeats every few metres in the export, and AC's own
//! shaders cannot be changed, so the fix lives in the images. Two parts:
//!
//! - [`flatten`] takes the slow light and dark blotches out of a tileable detail, so
//!   no big dark patch shows as a grid of copies; the fine scan stays.
//! - [`drift`] is a land-wide macro colour (the land's `land_macro` slot, laid over the
//!   whole land square) with slow, never-repeating patches that break up what repeat
//!   is left. The preview uses the same images, so both show the same ground.

use super::procedural::fractal_octaves;
use super::{Image, MAX_SIDE};

/// Bytes per pixel.
const RGBA: usize = 4;
/// Colour channels that are flattened (alpha is left alone).
const COLOUR_CHANNELS: usize = 3;
/// The blur radius [`flatten`] measures the slow colour with, as a share of the side
/// (one over this): blotches wider than about twice that are removed.
const FLATTEN_RADIUS_DIVISOR: u32 = 8;
/// How many times the box blur runs (two passes give a smooth, tent-shaped blur).
const BLUR_PASSES: usize = 2;
/// How much of the slow colour is removed, 0 (none) to 1 (all).
const FLATTEN_STRENGTH: f32 = 0.95;
/// The largest correction a pixel gets, as a ratio either way, so a near-black patch
/// is not blown up.
const MAX_CORRECTION: f32 = 2.0;
/// How far a pixel may stray from the channel's mean before it is eased back, as a
/// share of the mean: the soft limit that tones down dark tufts and bright pebbles,
/// the landmarks the eye finds repeating (T-235).
const LANDMARK_KNEE: f32 = 0.2;
/// Largest byte value as a float.
const MAX_BYTE: f32 = 255.0;
/// Noise seed of the brightness drift (after the textures' own seeds 1 to 7).
const DRIFT_BRIGHTNESS_SEED: u32 = 8;
/// Noise seed of the warm and cool tint drift.
const DRIFT_TINT_SEED: u32 = 9;
/// How much darker the darkest drift patch is than the lightest, 0 to 1.
const DRIFT_DEPTH: f32 = 0.3;
/// Cells across the coarsest drift noise, and the octaves stacked on it: with the
/// land's 4 km square that is patches from about 250 m down to about 4 m.
const DRIFT_NOISE: (u32, u32) = (16, 6);
/// How much the noise's narrow spread (it clusters round 0.5) is stretched to fill 0 to 1.
const DRIFT_CONTRAST: f32 = 2.6;
/// How far the tint swings red against blue at its strongest, as a share of the channel.
const DRIFT_TINT: f32 = 0.07;

/// `image` with its slow light and dark blotches taken out: each colour channel is
/// scaled by its mean over its own wrapped blur, so the average colour stays, the fine
/// detail stays, and the picture still tiles (the blur wraps at the edges).
///
/// # Panics
///
/// Never: the result is the source's size.
#[must_use]
pub fn flatten(image: &Image) -> Image {
    // Step 1: the slow colour of each channel is a wrapped blur of it.
    let (w, h) = (image.width() as usize, image.height() as usize);
    let radius = (image.width().min(image.height()) / FLATTEN_RADIUS_DIVISOR).max(1) as usize;
    let mut out = image.rgba().to_vec();
    for channel in 0..COLOUR_CHANNELS {
        let values: Vec<f32> = image
            .rgba()
            .chunks_exact(RGBA)
            .map(|p| f32::from(p[channel]))
            .collect();
        let mean = values.iter().sum::<f32>() / values.len() as f32;
        let mut slow = values.clone();
        for _ in 0..BLUR_PASSES {
            slow = blur_wrapped(&slow, (w, h), radius);
        }
        // Step 2: scale each pixel so its slow colour becomes the mean.
        for (i, (&v, &s)) in values.iter().zip(&slow).enumerate() {
            let ratio = (mean / s.max(1.0)).clamp(1.0 / MAX_CORRECTION, MAX_CORRECTION);
            let scale = 1.0 + FLATTEN_STRENGTH * (ratio - 1.0);
            let level = ease_landmarks(v * scale, mean);
            out[i * RGBA + channel] = level.clamp(0.0, MAX_BYTE).round() as u8;
        }
    }
    // The result is the source's size.
    Image::new(image.width(), image.height(), out).expect("flattened image matches its source")
}

/// `level` with its distance from `mean` eased by a tanh soft limit at
/// [`LANDMARK_KNEE`] of the mean: small differences pass almost unchanged, large ones
/// flatten out, so one loud dark patch no longer stands out as a repeated landmark.
fn ease_landmarks(level: f32, mean: f32) -> f32 {
    let knee = (mean * LANDMARK_KNEE).max(1.0);
    mean + knee * ((level - mean) / knee).tanh()
}

/// One box blur of `values` (a `w` by `h` grid, row by row) with the given `radius`,
/// wrapping at every edge, as two running-sum passes (along rows, then columns).
fn blur_wrapped(values: &[f32], (w, h): (usize, usize), radius: usize) -> Vec<f32> {
    // Step 1: along each row.
    let mut rows = vec![0.0; values.len()];
    for y in 0..h {
        let line: Vec<f32> = (0..w).map(|x| values[y * w + x]).collect();
        for (x, v) in blur_line(&line, radius).into_iter().enumerate() {
            rows[y * w + x] = v;
        }
    }
    // Step 2: down each column.
    let mut out = vec![0.0; values.len()];
    for x in 0..w {
        let line: Vec<f32> = (0..h).map(|y| rows[y * w + x]).collect();
        for (y, v) in blur_line(&line, radius).into_iter().enumerate() {
            out[y * w + x] = v;
        }
    }
    out
}

/// A box blur of one wrapped line: each value becomes the mean of the `2 * radius + 1`
/// values round it, by a running sum.
fn blur_line(line: &[f32], radius: usize) -> Vec<f32> {
    // The window never needs to be wider than the line.
    let n = line.len();
    let radius = radius.min(n.saturating_sub(1) / 2);
    let width = (2 * radius + 1) as f32;
    let at = |i: isize| line[i.rem_euclid(n as isize) as usize];
    // Start with the window round pixel 0, then slide it one pixel at a time.
    let r = radius as isize;
    let mut sum: f32 = (-r..=r).map(at).sum();
    let mut out = Vec::with_capacity(n);
    for i in 0..n as isize {
        out.push(sum / width);
        sum += at(i + r + 1) - at(i - r);
    }
    out
}

/// The land's macro colour with no photo: slow, never-repeating patches of lighter and
/// darker, warmer and cooler ground, `side` pixels square (clamped to 1 to
/// [`MAX_SIDE`]), to be stretched over the whole land. It only ever darkens (a macro
/// cannot brighten), by at most [`DRIFT_DEPTH`].
///
/// # Panics
///
/// Never: the side is clamped, so the data always fits.
#[must_use]
pub fn drift(side: u32) -> Image {
    let side = side.clamp(1, MAX_SIDE);
    let mut data = Vec::with_capacity((side * side) as usize * RGBA);
    for y in 0..side {
        for x in 0..side {
            // Step 1: two independent smooth noises, one for brightness, one for tint.
            let (u, v) = (x as f32 / side as f32, y as f32 / side as f32);
            let spread = |seed| {
                let n = fractal_octaves(u, v, seed, DRIFT_NOISE);
                ((n - 0.5) * DRIFT_CONTRAST + 0.5).clamp(0.0, 1.0)
            };
            let shade = 1.0 - DRIFT_DEPTH * spread(DRIFT_BRIGHTNESS_SEED);
            let tint = (spread(DRIFT_TINT_SEED) - 0.5) * 2.0 * DRIFT_TINT;
            // Step 2: a positive tint warms (less blue), a negative one cools (less red).
            let red = shade * (1.0 - tint.min(0.0).abs());
            let blue = shade * (1.0 - tint.max(0.0));
            let byte = |c: f32| (c * MAX_BYTE).round().clamp(0.0, MAX_BYTE) as u8;
            data.extend([byte(red), byte(shade), byte(blue), u8::MAX]);
        }
    }
    // The side is clamped above, so dimensions and data always match.
    Image::new(side, side, data).expect("clamped drift image is valid")
}

#[cfg(test)]
mod tests;
