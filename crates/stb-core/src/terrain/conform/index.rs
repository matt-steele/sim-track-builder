//! The road's segments bucketed by square blocks of grid nodes, so each node tests
//! only the segments that can reach it. Working node by node keeps each node's blend
//! in a few registers instead of a large array visited once per segment, which is
//! what made the conform step memory-bound once the gap fill grew each node's state.

use std::ops::RangeInclusive;

use super::RoadSample;
use crate::terrain::GridSpec;

/// Side of a block of nodes sharing one segment list. Small, so a node rarely tests
/// a segment that cannot reach it; large enough that the lists stay short.
pub(super) const BLOCK_NODES: usize = 4;

/// Road segments listed per block of grid nodes, with how far each reaches.
#[derive(Debug, Clone)]
pub(super) struct SegmentIndex {
    /// Blocks along a row of the grid.
    blocks_x: usize,
    /// How far past its edge each segment can change the ground, metres.
    reaches: Vec<f64>,
    /// Per block (row-major), the segments whose padded box touches it, in road order.
    blocks: Vec<Vec<u32>>,
}

impl SegmentIndex {
    /// Lists the segments of `samples` (consecutive samples form one) on the grid
    /// `spec`, where `reach_of` says how far past its edge each can change the ground.
    pub(super) fn new(
        spec: &GridSpec,
        samples: &[RoadSample],
        reach_of: impl Fn(&RoadSample, &RoadSample) -> f64,
    ) -> Self {
        // One list per block, covering the whole grid.
        let blocks_x = spec.cols.div_ceil(BLOCK_NODES);
        let blocks_y = spec.rows.div_ceil(BLOCK_NODES);
        let mut index = Self {
            blocks_x,
            reaches: Vec::with_capacity(samples.len()),
            blocks: vec![Vec::new(); blocks_x * blocks_y],
        };
        for (segment, pair) in samples.windows(2).enumerate() {
            let (a, b) = (&pair[0], &pair[1]);
            let reach = reach_of(a, b);
            index.reaches.push(reach);
            // The segment joins every block its box, padded by width and reach, touches.
            let pad = a.half_width_m.max(b.half_width_m) + reach;
            let lo = [
                a.position.x.min(b.position.x) - pad,
                a.position.z.min(b.position.z) - pad,
            ];
            let hi = [
                a.position.x.max(b.position.x) + pad,
                a.position.z.max(b.position.z) + pad,
            ];
            let Some((cols, rows)) = node_box(spec, lo, hi) else {
                continue;
            };
            let id = u32::try_from(segment).unwrap_or(u32::MAX);
            for by in rows.start() / BLOCK_NODES..=rows.end() / BLOCK_NODES {
                for bx in cols.start() / BLOCK_NODES..=cols.end() / BLOCK_NODES {
                    index.blocks[by * blocks_x + bx].push(id);
                }
            }
        }
        index
    }

    /// The segments that may reach node (`col`, `row`), in road order.
    pub(super) fn near(&self, col: usize, row: usize) -> &[u32] {
        &self.blocks[row / BLOCK_NODES * self.blocks_x + col / BLOCK_NODES]
    }

    /// How far past its edge `segment` can change the ground, metres.
    pub(super) fn reach(&self, segment: usize) -> f64 {
        self.reaches[segment]
    }
}

/// The node columns and rows inside the world box `lo`..`hi` (X, Z), or `None`
/// when the box misses the grid.
pub(super) fn node_box(
    spec: &GridSpec,
    lo: [f64; 2],
    hi: [f64; 2],
) -> Option<(RangeInclusive<usize>, RangeInclusive<usize>)> {
    // The first node at or after each low edge to the last at or before each high edge, on the grid.
    let (c0, r0) = spec.to_grid(lo[0], lo[1]);
    let (c1, r1) = spec.to_grid(hi[0], hi[1]);
    let span = |a: f64, b: f64, n: usize| {
        let last = (n - 1) as f64;
        (b >= 0.0 && a <= last).then(|| a.ceil().max(0.0) as usize..=b.floor().min(last) as usize)
    };
    Some((span(c0, c1, spec.cols)?, span(r0, r1, spec.rows)?))
}

#[cfg(test)]
mod tests;
