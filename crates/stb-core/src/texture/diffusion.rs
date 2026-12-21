//! Procedural textures for energy diffusion layers (the urethane lining of a metal
//! barrier): red standoff blocks with gaps, grey crash blocks and the same with a
//! generic advertising surface. Like the other wall textures they need no art assets
//! and are deterministic. The advertising art is placeholder stripes, no real brand.

use super::Image;
use super::barrier::{grain, pattern};
use super::procedural::fractal;
use crate::wall::{CRASH_TILE_M, DEFAULT_TILE_M};

/// Metres of wall along one standoff repeat.
const STANDOFF_TILE_M: f32 = DEFAULT_TILE_M as f32;
/// Metres between the starts of two standoff blocks.
const STANDOFF_PITCH_M: f32 = 1.0;
/// Metres of one standoff block along the wall; the rest of the pitch is the gap.
const STANDOFF_BLOCK_M: f32 = 0.6;
/// Metres of darker edge around a standoff block.
const STANDOFF_EDGE_M: f32 = 0.04;
/// A standoff's red (R, G, B), and how much its edge darkens it.
const STANDOFF_RED: [f32; 3] = [196.0, 30.0, 28.0];
/// Share of the red kept at a block's edge.
const STANDOFF_EDGE_KEEP: f32 = 0.6;
/// How far noise moves the red.
const STANDOFF_NOISE: f32 = 0.08;
/// Noise seed of the standoff texture.
const STANDOFF_SEED: u32 = 14;
/// Metres of crash layer along one texture repeat.
const CRASH_REPEAT_M: f32 = CRASH_TILE_M as f32;
/// Share of a crash texture's height holding the sides (the rest is the top).
const SIDE_BAND: f32 = 0.5;
/// Crash urethane's base grey and how far noise moves it.
const CRASH_GREY: (f32, f32) = (150.0, 10.0);
/// Metres between the seams of the crash blocks, and a seam's width and grey.
const CRASH_SEAM: (f32, f32, f32) = (2.0, 0.03, 70.0);
/// Noise seed of the crash textures.
const CRASH_SEED: u32 = 15;
/// Metres up a side the advertising surface is tall, for sizing its stripes.
const AD_HEIGHT_M: f32 = 0.6;
/// Share of the surface's height, at its top and its foot, the plain border covers.
const AD_BORDER: f32 = 0.18;
/// Placeholder advertising colours: border, background and stripe (R, G, B).
const AD_COLOURS: [[f32; 3]; 3] = [
    [38.0, 66.0, 148.0],
    [236.0, 236.0, 232.0],
    [232.0, 120.0, 28.0],
];
/// Metres between the starts of two stripes, and the share of it a stripe covers.
const AD_STRIPE: (f32, f32) = (0.5, 0.5);
/// Fully opaque alpha.
const OPAQUE: f32 = 255.0;
/// Fully clear alpha.
const CLEAR: f32 = 0.0;

/// A tileable standoff texture: red urethane blocks along the wall with clear gaps
/// between them, whole from top to foot.
#[must_use]
pub fn standoff(size: u32) -> Image {
    pattern(size, |u, v| {
        let along_m = u * STANDOFF_TILE_M;
        let in_pitch = along_m.rem_euclid(STANDOFF_PITCH_M);
        if in_pitch >= STANDOFF_BLOCK_M {
            return [0.0, 0.0, 0.0, CLEAR];
        }
        // Darker where the block's edge turns away, and a little noise.
        let edge = !(STANDOFF_EDGE_M..=STANDOFF_BLOCK_M - STANDOFF_EDGE_M).contains(&in_pitch);
        let keep = if edge { STANDOFF_EDGE_KEEP } else { 1.0 };
        let noise = 1.0 + (fractal(u, v, STANDOFF_SEED) - 0.5) * 2.0 * STANDOFF_NOISE;
        let [r, g, b] = STANDOFF_RED.map(|c| c * keep * noise);
        [r, g, b, OPAQUE]
    })
}

/// The grey of crash urethane at (`along_m` along the repeat), with a seam between
/// blocks.
fn crash_grey(along_m: f32, noise: f32) -> f32 {
    let in_block = along_m.rem_euclid(CRASH_SEAM.0);
    if (CRASH_SEAM.1..=CRASH_SEAM.0 - CRASH_SEAM.1).contains(&in_block) {
        grain(CRASH_GREY.0, noise, CRASH_GREY.1)
    } else {
        CRASH_SEAM.2
    }
}

/// The placeholder advertising surface at (`along_m` along the repeat, `down` the
/// face, 0 at the top and 1 at the foot): a border top and foot with diagonal
/// stripes between.
fn ad_surface(along_m: f32, down: f32) -> [f32; 3] {
    if !(AD_BORDER..=1.0 - AD_BORDER).contains(&down) {
        return AD_COLOURS[0];
    }
    let slanted = (along_m + down * AD_HEIGHT_M).rem_euclid(AD_STRIPE.0) / AD_STRIPE.0;
    AD_COLOURS[if slanted < AD_STRIPE.1 { 2 } else { 1 }]
}

/// A crash block texture in two bands like the tyre wall's: grey urethane on the
/// sides (`ad`: the advertising surface instead) and on the top.
fn crash_texture(size: u32, ad: bool) -> Image {
    pattern(size, |u, v| {
        let noise = fractal(u, v, CRASH_SEED);
        let along_m = u * CRASH_REPEAT_M;
        if ad && v < SIDE_BAND {
            let [r, g, b] = ad_surface(along_m, v / SIDE_BAND);
            return [r, g, b, OPAQUE];
        }
        let grey = crash_grey(along_m, noise);
        [grey, grey, grey, OPAQUE]
    })
}

/// A tileable crash block texture: uninterrupted grey urethane in blocks.
#[must_use]
pub fn crash(size: u32) -> Image {
    crash_texture(size, false)
}

/// A tileable crash block texture with a generic advertising surface on its sides.
#[must_use]
pub fn crash_ad(size: u32) -> Image {
    crash_texture(size, true)
}

#[cfg(test)]
mod tests;
