//! The metal barrier: three ribbed rails stacked edge to edge from the top, each swept
//! along the wall, bolted to square posts every 3 m (10 ft).

use super::builder::Piece;
use super::frame::{Frame, frame_at, length_m};
use super::shapes::{solid, sweep};
use crate::wall::ARMCO_POST_SPACING_M;

/// Rails stacked from the top; with the wall's usual height they stand about 3 ft high.
pub(super) const RAIL_COUNT: usize = 3;
/// How far a rib stands out from the rail's face, metres.
const RIB_M: f64 = 0.05;
/// How thick the rail's steel is, metres (the back strip stands this far behind).
const STEEL_M: f64 = 0.004;
/// The profile's points down one rail, as shares of its height: a W of two ribs.
const W_SHAPE: [(f64, f64); 5] = [(0.0, 0.0), (1.0, 0.25), (0.0, 0.5), (1.0, 0.75), (0.0, 1.0)];
/// How wide a post is along the wall, and how deep across it, metres.
const POST_SIZE_M: (f64, f64) = (0.1, 0.12);
/// How far a post's front is behind the rails' back, metres.
const POST_GAP_M: f64 = 0.002;
/// Metres of rail per texture repeat.
const RAIL_TILE_M: f64 = ARMCO_POST_SPACING_M;
/// Where on the Armco texture the plain rail steel is (its first rail's middle), as v.
const STEEL_V: f64 = 0.04;
/// Share of that rail the profile's height maps onto, as v.
const STEEL_V_SPAN: f64 = 0.05;

/// The (out, drop) points of the front of rail `index`, the stack `height_m` tall in all.
fn front(index: usize, height_m: f64) -> Vec<(f64, f64)> {
    let each = height_m / RAIL_COUNT as f64;
    W_SHAPE
        .iter()
        .map(|(rib, share)| (rib * RIB_M, (index as f64 + share) * each))
        .collect()
}

/// A rail's texture position: steel along the wall, ribs across its height.
fn steel_uv(along_m: f64, point: (f64, f64)) -> (f64, f64) {
    (
        along_m / RAIL_TILE_M,
        STEEL_V + STEEL_V_SPAN * (point.0 / RIB_M),
    )
}

/// The pieces of the barrier over `frames`: rails (front and back strips) per step,
/// then the posts.
pub(super) fn pieces(frames: &[Frame], height_m: f64) -> Vec<Piece> {
    let mut pieces = Vec::new();
    // Step 1: each section pair's rails, both sides so they show from behind.
    for pair in frames.windows(2) {
        for index in 0..RAIL_COUNT {
            let front = front(index, height_m);
            let back: Vec<(f64, f64)> =
                front.iter().rev().map(|(o, d)| (o + STEEL_M, *d)).collect();
            pieces.push(sweep(&pair[0], &pair[1], &front, &steel_uv));
            pieces.push(sweep(&pair[0], &pair[1], &back, &steel_uv));
        }
    }
    // Step 2: a post at each spacing and one at the end.
    pieces.extend(posts(frames));
    pieces
}

/// The posts along `frames`: every [`ARMCO_POST_SPACING_M`] and at the far end.
fn posts(frames: &[Frame]) -> Vec<Piece> {
    let total = length_m(frames);
    let count = (total / ARMCO_POST_SPACING_M).ceil() as u32;
    let mut at: Vec<f64> = (0..count)
        .map(|k| f64::from(k) * ARMCO_POST_SPACING_M)
        .collect();
    at.push(total);
    let half = POST_SIZE_M.0 / 2.0;
    at.iter()
        .map(|s| {
            // The post's block runs `half` either side of its station, kept on the wall.
            let (a, _) = frame_at(frames, (s - half).max(0.0));
            let (b, _) = frame_at(frames, (s + half).min(total));
            let out = (
                RIB_M + STEEL_M + POST_GAP_M,
                RIB_M + STEEL_M + POST_GAP_M + POST_SIZE_M.1,
            );
            solid(&a, &b, out, (0.0, f64::INFINITY), &steel_uv)
        })
        .collect()
}

#[cfg(test)]
mod tests;
