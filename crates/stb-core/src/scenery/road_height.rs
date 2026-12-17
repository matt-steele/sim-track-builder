//! The heights of a road's surface over a spot on the map (T-253), read from its
//! frames, so the 3D preview can stand a structure on a bridge deck or the pit road the
//! way the export stands it on the collision probe: each layer of road over the spot,
//! not just the ground.

use crate::track::Frame;

/// Heights closer than this at one spot are the same layer, metres.
const SAME_LAYER_M: f64 = 0.05;

/// The heights of the road made of `frames` over world (`x`, `z`), lowest first, one
/// per layer; a closed road also joins its last frame to its first. Empty where the
/// spot is off the road. A frame's height is its centre's, plus the banking across.
#[must_use]
pub fn road_heights(frames: &[Frame], closed: bool, x: f64, z: f64) -> Vec<f64> {
    // Step 1: the road's height over the spot on every stretch between two frames.
    let wrap = usize::from(closed && frames.len() > 1);
    let mut heights: Vec<f64> = (0..frames.len().saturating_sub(1) + wrap)
        .filter_map(|i| stretch_height(&frames[i], &frames[(i + 1) % frames.len()], (x, z)))
        .collect();
    // Step 2: neighbouring stretches share an edge, so merge heights of one layer.
    heights.sort_by(f64::total_cmp);
    heights.dedup_by(|a, b| (*a - *b).abs() < SAME_LAYER_M);
    heights
}

/// The road's height over (`x`, `z`) between frames `a` and `b`, if the spot lies
/// along the stretch and within the road's width at that point.
fn stretch_height(a: &Frame, b: &Frame, (x, z): (f64, f64)) -> Option<f64> {
    // Step 1: how far along the stretch the spot projects (0 at `a`, 1 at `b`).
    let (dx, dz) = (b.position.x - a.position.x, b.position.z - a.position.z);
    let length_sq = dx * dx + dz * dz;
    if length_sq <= f64::EPSILON {
        return None;
    }
    let (px, pz) = (x - a.position.x, z - a.position.z);
    let along = (px * dx + pz * dz) / length_sq;
    if !(0.0..=1.0).contains(&along) {
        return None;
    }
    // Step 2: how far to the side of the centre line, against the width there.
    let lerp = |from: f64, to: f64| from + (to - from) * along;
    let side =
        lerp(a.side.x, b.side.x) * (px - along * dx) + lerp(a.side.z, b.side.z) * (pz - along * dz);
    let reach = if side >= 0.0 {
        lerp(a.half_width_left, b.half_width_left)
    } else {
        lerp(a.half_width_right, b.half_width_right)
    };
    if side.abs() > reach {
        return None;
    }
    // Step 3: the centre's height along the stretch, plus the banking across.
    let bank = lerp(a.cross_slope, b.cross_slope) * side;
    Some(lerp(a.position.y, b.position.y) + bank)
}

#[cfg(test)]
mod tests;
