//! Keeping the photo's own road off the land (T-219, track-edge blend).
//!
//! The site photo shows the real road, its kerbs and white lines. The land lies under
//! our own road, whose edge never matches the photo's exactly, so a strip of the photo's
//! asphalt, kerb or paint peeked out beside ours. This module finds the ground our road
//! covers (its width plus [`EDGE_MARGIN_M`] either side) and repaints that ground with
//! the colour of the nearest ground beside it, so the land's colour runs straight in
//! under the road's edge and no photographed road shows.

use crate::mesh::PlanFrame;
use crate::track::{DEFAULT_MAX_STEP_M, Frame};

/// Metres past the road's edge that count as road: room for the kerbs, white lines and
/// the photo's slight misalignment with our road.
pub const EDGE_MARGIN_M: f64 = 4.0;
/// Radius, in pixels, of the box that averages the ground beside the road before it is
/// spread under it, so one stone or paint fleck does not become a streak.
const BLUR_RADIUS_PX: i64 = 2;
/// Bytes per pixel.
const RGBA: usize = 4;
/// "No source pixel found yet" in the nearest-ground search.
const NONE: u32 = u32::MAX;
/// Neighbour offsets (column, row) the nearest-ground search looks across.
const NEIGHBOURS: [(i64, i64); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

/// Which pixels of the `side` by `side` land image (laid over `frame`) our `road` covers,
/// with [`EDGE_MARGIN_M`] either side, as a row-major mask.
#[must_use]
pub fn road_footprint(road: &[Frame], frame: &PlanFrame, side: u32) -> Vec<bool> {
    // Step 1: the road's two edges at every frame, in pixel units.
    let per_pixel = frame.size_m / f64::from(side);
    let edges: Vec<[[f64; 2]; 2]> = road
        .iter()
        .map(|f| {
            let at = |lateral: f64| {
                let p = f.position + f.side * lateral;
                [
                    (p.x - frame.min_x) / per_pixel,
                    (p.z - frame.min_z) / per_pixel,
                ]
            };
            [
                at(f.half_width_left + EDGE_MARGIN_M),
                at(-(f.half_width_right + EDGE_MARGIN_M)),
            ]
        })
        .collect();
    // Step 2: a quad between each pair of neighbouring frames, and the closing pair of a lap.
    let mut covered = vec![false; (side as usize).pow(2)];
    for (a, b) in edges.iter().zip(edges.iter().skip(1)) {
        stamp_quad(&mut covered, side, [a[0], a[1], b[1], b[0]]);
    }
    if let (Some(first), Some(last)) = (road.first(), road.last())
        && road.len() > 2
        && (first.position - last.position).length() <= DEFAULT_MAX_STEP_M * 2.0
    {
        let (a, b) = (&edges[edges.len() - 1], &edges[0]);
        stamp_quad(&mut covered, side, [a[0], a[1], b[1], b[0]]);
    }
    covered
}

/// Marks the pixels whose centre lies in the quad `corners` (pixel units, in order round it).
fn stamp_quad(covered: &mut [bool], side: u32, corners: [[f64; 2]; 4]) {
    // Step 1: the box of pixels the quad can touch, clamped to the image.
    let bound = |axis: usize, pick: fn(f64, f64) -> f64, start: f64| {
        corners.iter().map(|c| c[axis]).fold(start, pick)
    };
    let last = f64::from(side - 1);
    let lo = |axis| bound(axis, f64::min, f64::MAX).floor().clamp(0.0, last) as u32;
    let hi = |axis| bound(axis, f64::max, f64::MIN).ceil().clamp(0.0, last) as u32;
    // Step 2: each pixel centre in the box inside either half of the quad.
    for row in lo(1)..=hi(1) {
        for column in lo(0)..=hi(0) {
            let p = [f64::from(column) + 0.5, f64::from(row) + 0.5];
            if in_triangle(p, corners[0], corners[1], corners[2])
                || in_triangle(p, corners[0], corners[2], corners[3])
            {
                covered[(row * side + column) as usize] = true;
            }
        }
    }
}

/// Whether `p` lies in (or on the edge of) the triangle `a`, `b`, `c`, whichever way round.
fn in_triangle(p: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> bool {
    // The side of each edge `p` is on; a point inside is on the same side of all three.
    let cross =
        |o: [f64; 2], u: [f64; 2]| (u[0] - o[0]) * (p[1] - o[1]) - (u[1] - o[1]) * (p[0] - o[0]);
    let signs = [cross(a, b), cross(b, c), cross(c, a)];
    signs.iter().all(|s| *s >= 0.0) || signs.iter().all(|s| *s <= 0.0)
}

/// Repaints the `covered` pixels of the `side` square RGBA image `rgba` with the colour
/// of the nearest uncovered pixel (averaged with its neighbours that are uncovered too).
/// Does nothing when every pixel is covered.
pub fn fill_covered(rgba: &mut [u8], side: u32, covered: &[bool]) {
    // Step 1: the uncovered colour, smoothed, and which uncovered pixel is nearest to each.
    let ground = blurred_ground(rgba, side, covered);
    let nearest = nearest_ground(covered, side);
    // Step 2: every covered pixel takes its nearest ground's colour.
    for (i, (&hidden, &source)) in covered.iter().zip(&nearest).enumerate() {
        if hidden && source != NONE {
            for (channel, value) in ground[source as usize].iter().enumerate() {
                rgba[i * RGBA + channel] = value.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// The colour of each pixel averaged over a box of [`BLUR_RADIUS_PX`] that counts only
/// uncovered pixels (a covered pixel's own entry is meaningless and never read).
fn blurred_ground(rgba: &[u8], side: u32, covered: &[bool]) -> Vec<[f32; 3]> {
    let n = i64::from(side);
    let mut out = vec![[0.0_f32; 3]; covered.len()];
    for row in 0..n {
        for column in 0..n {
            // Step 1: a covered pixel's own entry is never read, so skip it.
            if covered[(row * n + column) as usize] {
                continue;
            }
            // Step 2: add up the uncovered pixels of the box.
            let (mut sum, mut count) = ([0.0_f32; 3], 0.0_f32);
            for y in (row - BLUR_RADIUS_PX).max(0)..=(row + BLUR_RADIUS_PX).min(n - 1) {
                for x in (column - BLUR_RADIUS_PX).max(0)..=(column + BLUR_RADIUS_PX).min(n - 1) {
                    let at = (y * n + x) as usize;
                    if !covered[at] {
                        count += 1.0;
                        for (s, v) in sum.iter_mut().zip(&rgba[at * RGBA..]) {
                            *s += f32::from(*v);
                        }
                    }
                }
            }
            // Step 3: their mean (a box with none keeps zero and is never read).
            out[(row * n + column) as usize] = sum.map(|s| s / count.max(1.0));
        }
    }
    out
}

/// For each pixel, the index of the nearest uncovered pixel ([`NONE`] if there is none),
/// found by passing the best guess across the image forwards and backwards.
fn nearest_ground(covered: &[bool], side: u32) -> Vec<u32> {
    let n = i64::from(side);
    // Step 1: an uncovered pixel is its own nearest.
    let mut nearest: Vec<u32> = covered
        .iter()
        .enumerate()
        .map(|(i, &hidden)| if hidden { NONE } else { i as u32 })
        .collect();
    // Step 2: one pass from the top left and one from the bottom right.
    for backwards in [false, true] {
        for step in 0..n * n {
            let i = if backwards { n * n - 1 - step } else { step };
            let (column, row) = (i % n, i / n);
            let mut best = nearest[i as usize];
            for (dx, dy) in NEIGHBOURS {
                let (x, y) = (column + dx, row + dy);
                if (0..n).contains(&x) && (0..n).contains(&y) {
                    let candidate = nearest[(y * n + x) as usize];
                    if candidate != NONE && closer(candidate, best, (column, row), n) {
                        best = candidate;
                    }
                }
            }
            nearest[i as usize] = best;
        }
    }
    nearest
}

/// Whether pixel index `this` is nearer than `other` (which may be [`NONE`]) to pixel `at`
/// (column, row) in an image `n` pixels wide.
fn closer(this: u32, other: u32, at: (i64, i64), n: i64) -> bool {
    let squared = |index: u32| {
        let (dx, dy) = (i64::from(index) % n - at.0, i64::from(index) / n - at.1);
        dx * dx + dy * dy
    };
    other == NONE || squared(this) < squared(other)
}

#[cfg(test)]
mod tests;
