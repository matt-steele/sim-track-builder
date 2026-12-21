//! The diffusion layers: the red standoffs, separate blocks along the wall with a gap
//! between each, and the grey crash layer, one unbroken slab. Both stand the wall's
//! full height.

use super::builder::Piece;
use super::frame::{Frame, frame_at, length_m};
use super::shapes::solid;

/// Metres between the starts of two standoff blocks.
const PITCH_M: f64 = 1.0;
/// Metres of one block along the wall; the rest of the pitch is the gap.
const BLOCK_M: f64 = 0.6;
/// Metres of wall per texture repeat of the standoff texture.
const TILE_M: f64 = crate::wall::DEFAULT_TILE_M;
/// Where on the standoff texture a block is plain red: the middle of its first block.
const RED_U: f64 = BLOCK_M / 2.0 / TILE_M;
/// The texture's side band is its top half; this is its middle.
const SIDE_V: f64 = 0.25;

/// The texture position of every point of a block: plain red.
fn red_uv(_along_m: f64, _point: (f64, f64)) -> (f64, f64) {
    (RED_U, SIDE_V)
}

/// Metres of wall per texture repeat of the crash layer.
const CRASH_TILE_M: f64 = crate::wall::CRASH_TILE_M;

/// The texture position of a crash slab: along the wall, in the middle of the side band.
fn crash_uv(along_m: f64, _point: (f64, f64)) -> (f64, f64) {
    (along_m / CRASH_TILE_M, SIDE_V)
}

/// The crash layer: one slab over each pair of sections, so it follows the wall's curve.
pub(super) fn slab(frames: &[Frame]) -> Vec<Piece> {
    frames
        .windows(2)
        .map(|pair| {
            solid(
                &pair[0],
                &pair[1],
                (0.0, pair[0].width_m),
                (0.0, f64::INFINITY),
                &crash_uv,
            )
        })
        .collect()
}

/// One standoff block per pitch along `frames`, the last cut short to the wall's end.
pub(super) fn pieces(frames: &[Frame]) -> Vec<Piece> {
    let total = length_m(frames);
    let count = (total / PITCH_M).ceil() as u32;
    (0..count)
        .map(|k| f64::from(k) * PITCH_M)
        .map(|s| {
            let (a, _) = frame_at(frames, s);
            let (b, _) = frame_at(frames, (s + BLOCK_M).min(total));
            solid(&a, &b, (0.0, a.width_m), (0.0, f64::INFINITY), &red_uv)
        })
        .collect()
}

#[cfg(test)]
mod tests;
