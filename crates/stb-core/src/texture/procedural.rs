//! Procedural road and grass textures, so the first export needs no art assets.
//!
//! Both use tileable value noise: the lattice wraps, so the edges of the
//! image match and the texture repeats without seams. Output is deterministic.

use super::{Image, MAX_SIDE};
use crate::kerb::KerbColours;

/// Spacing between texture seeds, so no two textures share an octave's noise lattice.
const SEED_STRIDE: u32 = 100;
/// Noise octaves summed for each texture.
const OCTAVES: u32 = 4;
/// Base lattice cells across the image for the first octave.
const BASE_CELLS: u32 = 8;
/// Asphalt base grey and how far noise moves it, 0 to 255.
const ASPHALT_BASE: f32 = 70.0;
/// Asphalt grey swing from noise.
const ASPHALT_RANGE: f32 = 40.0;
/// Grass base colour (R, G, B).
const GRASS_BASE: [f32; 3] = [48.0, 98.0, 36.0];
/// Grass colour swing from noise.
const GRASS_RANGE: [f32; 3] = [30.0, 45.0, 20.0];

/// Asphalt runoff's base grey: a little lighter than the road, so the edge shows.
const RUNOFF_BASE: f32 = 92.0;
/// Gravel's base colour (R, G, B): a warm, pale stone.
const GRAVEL_BASE: [f32; 3] = [176.0, 152.0, 112.0];
/// Gravel colour swing from noise: coarse and contrasty.
const GRAVEL_RANGE: [f32; 3] = [50.0, 45.0, 40.0];
/// Sand's base colour (R, G, B).
const SAND_BASE: [f32; 3] = [214.0, 194.0, 142.0];
/// Sand colour swing from noise: fine and soft.
const SAND_RANGE: [f32; 3] = [18.0, 16.0, 14.0];
/// Noise seed of the runoff texture.
const RUNOFF_SEED: u32 = 3;
/// Noise seed of the gravel texture.
const GRAVEL_SEED: u32 = 4;
/// Noise seed of the sand texture.
const SAND_SEED: u32 = 5;
/// Noise seed of the asphalt texture.
const ASPHALT_SEED: u32 = 1;
/// Noise seed of the grass texture.
const GRASS_SEED: u32 = 2;
/// How much bluer than grey the asphalt is (blue channel multiplier).
const ASPHALT_BLUE_TINT: f32 = 1.02;

/// Colour of a slot with no pattern (never used by a kerb): the default kerb white.
const KERB_WHITE_FALLBACK: [f32; 3] = [232.0, 232.0, 226.0];
/// Kerb colour swing from noise: a little wear on the paint.
const KERB_RANGE: f32 = 14.0;
/// Noise seed of the kerb texture.
const KERB_SEED: u32 = 6;

/// A pseudo-random value in 0..1 for lattice point `(x, y)` and `seed`.
fn hash(x: u32, y: u32, seed: u32) -> f32 {
    // A small integer hash (xorshift-multiply mix), then scaled to 0..1.
    let mut h =
        x.wrapping_mul(0x85eb_ca6b) ^ y.wrapping_mul(0xc2b2_ae35) ^ seed.wrapping_mul(0x27d4_eb2f);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h & 0x00ff_ffff) as f32 / 16_777_216.0
}

/// Smooth value noise at `(u, v)` in 0..1, with a lattice of `cells` cells that wraps.
fn value_noise(u: f32, v: f32, cells: u32, seed: u32) -> f32 {
    // Find the cell and the position inside it, with smoothstep easing.
    let (fx, fy) = (u * cells as f32, v * cells as f32);
    let (x0, y0) = (fx.floor() as u32 % cells, fy.floor() as u32 % cells);
    let (x1, y1) = ((x0 + 1) % cells, (y0 + 1) % cells);
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (tx, ty) = (ease(fx.fract()), ease(fy.fract()));
    // Blend the four corners.
    let top = hash(x0, y0, seed) * (1.0 - tx) + hash(x1, y0, seed) * tx;
    let bottom = hash(x0, y1, seed) * (1.0 - tx) + hash(x1, y1, seed) * tx;
    top * (1.0 - ty) + bottom * ty
}

/// Fractal noise at `(u, v)` in 0..1: octaves of value noise, each twice as fine and half as strong.
pub(super) fn fractal(u: f32, v: f32, seed: u32) -> f32 {
    fractal_octaves(u, v, seed, (BASE_CELLS, OCTAVES))
}

/// Fractal noise at `(u, v)` in 0..1 from `octaves` octaves of value noise, the first
/// with `base_cells` cells across, each next twice as fine and half as strong.
pub(super) fn fractal_octaves(u: f32, v: f32, seed: u32, (base_cells, octaves): (u32, u32)) -> f32 {
    let (mut sum, mut weight, mut total) = (0.0, 1.0, 0.0);
    for octave in 0..octaves {
        let octave_seed = seed * SEED_STRIDE + octave;
        sum += weight * value_noise(u, v, base_cells << octave, octave_seed);
        total += weight;
        weight /= 2.0;
    }
    sum / total
}

/// Builds a square image whose colour at each pixel comes from `colour(noise)`.
fn square(size: u32, seed: u32, colour: impl Fn(f32) -> [f32; 3]) -> Image {
    square_rows(size, seed, |n, _, _| colour(n))
}

/// Builds a square image whose colour at each pixel comes from `colour(noise, u, v)`,
/// where `u` and `v` are how far across and down the image the pixel is, 0 to 1.
fn square_rows(size: u32, seed: u32, colour: impl Fn(f32, f32, f32) -> [f32; 3]) -> Image {
    let size = size.clamp(1, MAX_SIDE);
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let n = fractal(x as f32 / size as f32, y as f32 / size as f32, seed);
            let [r, g, b] = colour(n, x as f32 / size as f32, y as f32 / size as f32);
            rgba.extend([r, g, b, 255.0].map(|c| c.clamp(0.0, 255.0).round() as u8));
        }
    }
    // The side is clamped above, so dimensions and data always match.
    Image::new(size, size, rgba).expect("clamped square image is valid")
}

/// A tileable asphalt texture, `size` pixels square (clamped to 1 to [`MAX_SIDE`]).
#[must_use]
pub fn asphalt(size: u32) -> Image {
    square(size, ASPHALT_SEED, |n| {
        let grey = ASPHALT_BASE + (n - 0.5) * 2.0 * ASPHALT_RANGE;
        [grey, grey, grey * ASPHALT_BLUE_TINT]
    })
}

/// A tileable grass texture, `size` pixels square (clamped to 1 to [`MAX_SIDE`]).
#[must_use]
pub fn grass(size: u32) -> Image {
    square(size, GRASS_SEED, |n| {
        let swing = (n - 0.5) * 2.0;
        [0, 1, 2].map(|i| GRASS_BASE[i] + swing * GRASS_RANGE[i])
    })
}

/// A colour texture: `base` moved by up to `range` with the noise, per channel.
fn tinted(size: u32, seed: u32, base: [f32; 3], range: [f32; 3]) -> Image {
    square(size, seed, |n| {
        let swing = (n - 0.5) * 2.0;
        [0, 1, 2].map(|i| base[i] + swing * range[i])
    })
}

/// A tileable asphalt runoff texture: lighter than the road.
#[must_use]
pub fn runoff(size: u32) -> Image {
    square(size, RUNOFF_SEED, |n| {
        let grey = RUNOFF_BASE + (n - 0.5) * 2.0 * ASPHALT_RANGE;
        [grey, grey, grey * ASPHALT_BLUE_TINT]
    })
}

/// A tileable gravel texture.
#[must_use]
pub fn gravel(size: u32) -> Image {
    tinted(size, GRAVEL_SEED, GRAVEL_BASE, GRAVEL_RANGE)
}

/// A tileable sand texture.
#[must_use]
pub fn sand(size: u32) -> Image {
    tinted(size, SAND_SEED, SAND_BASE, SAND_RANGE)
}

/// A tileable kerb texture of the default red and white pattern, with a little noise for
/// worn paint.
#[must_use]
pub fn kerb(size: u32) -> Image {
    kerb_atlas(size, &[KerbColours::default()])
}

/// The kerb texture for a track whose kerbs use `schemes`: one slot across the image for
/// each pattern, whose colours run in bands down it (the V direction), with a little
/// noise for worn paint. A kerb's UVs pick its slot (`KerbShape::uv`).
#[must_use]
pub fn kerb_atlas(size: u32, schemes: &[KerbColours]) -> Image {
    let slots = schemes.len().max(1);
    square_rows(size, KERB_SEED, |n, u, v| {
        // The slot this column belongs to, and that pattern's colour at this height.
        let slot = ((u * slots as f32) as usize).min(slots - 1);
        let base = schemes
            .get(slot)
            .map_or(KERB_WHITE_FALLBACK, |s| s.colour_at(v).map(f32::from));
        let swing = (n - 0.5) * 2.0 * KERB_RANGE;
        base.map(|c| c + swing)
    })
}

#[cfg(test)]
mod tests;
