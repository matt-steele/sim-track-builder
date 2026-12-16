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
///
/// The lists are packed into one array (compressed rows): block `k`'s segments are
/// `segments[starts[k]..starts[k + 1]]`. Blocks no road reaches cost one offset each
/// and no allocation of their own.
#[derive(Debug, Clone)]
pub(super) struct SegmentIndex {
    /// Blocks along a row of the grid.
    blocks_x: usize,
    /// How far past its edge each segment can change the ground, metres (zero for one
    /// left out, which no block lists).
    reaches: Vec<f64>,
    /// Where each block's list starts in `segments`, plus one end offset (row-major blocks).
    starts: Vec<usize>,
    /// Every block's segments, block after block, each list in road order.
    segments: Vec<usize>,
}

/// The block columns and rows one segment's padded box touches.
type BlockBox = (RangeInclusive<usize>, RangeInclusive<usize>);

impl SegmentIndex {
    /// Lists the segments of `samples` (consecutive samples form one) on the grid
    /// `spec`, where `reach_of` says how far past its edge segment `k` (from sample `k`
    /// to the next) can change the ground, or `None` to leave it out.
    pub(super) fn new(
        spec: &GridSpec,
        samples: &[RoadSample],
        reach_of: impl Fn(usize, &RoadSample, &RoadSample) -> Option<f64>,
    ) -> Self {
        // Each segment's reach and the blocks its box, padded by width and reach, touches.
        let blocks_x = spec.cols.div_ceil(BLOCK_NODES);
        let blocks_y = spec.rows.div_ceil(BLOCK_NODES);
        let reaches: Vec<Option<f64>> = samples
            .windows(2)
            .enumerate()
            .map(|(k, p)| reach_of(k, &p[0], &p[1]))
            .collect();
        let boxes: Vec<Option<BlockBox>> = samples
            .windows(2)
            .zip(&reaches)
            .map(|(p, reach)| reach.and_then(|r| block_box(spec, &p[0], &p[1], r)))
            .collect();
        let reaches = reaches.into_iter().map(|r| r.unwrap_or(0.0)).collect();
        // Count each block's segments, then turn the counts into start offsets.
        let mut starts = vec![0; blocks_x * blocks_y + 1];
        for_each_block(&boxes, blocks_x, |block, _| starts[block + 1] += 1);
        for k in 1..starts.len() {
            starts[k] += starts[k - 1];
        }
        // Fill the lists in road order, each block's cursor starting at its offset.
        let mut cursor = starts.clone();
        let mut segments = vec![0; starts[starts.len() - 1]];
        for_each_block(&boxes, blocks_x, |block, segment| {
            segments[cursor[block]] = segment;
            cursor[block] += 1;
        });
        Self {
            blocks_x,
            reaches,
            starts,
            segments,
        }
    }

    /// The segments that may reach node (`col`, `row`), in road order.
    pub(super) fn near(&self, col: usize, row: usize) -> &[usize] {
        let block = row / BLOCK_NODES * self.blocks_x + col / BLOCK_NODES;
        &self.segments[self.starts[block]..self.starts[block + 1]]
    }

    /// How far past its edge `segment` can change the ground, metres.
    pub(super) fn reach(&self, segment: usize) -> f64 {
        self.reaches[segment]
    }
}

/// The blocks touched by the segment from `a` to `b`, padded by its width and `reach`,
/// or `None` when that box misses the grid.
fn block_box(spec: &GridSpec, a: &RoadSample, b: &RoadSample, reach: f64) -> Option<BlockBox> {
    // The node box first, then the blocks holding its corner nodes.
    let pad = a.half_width_m.max(b.half_width_m) + reach;
    let lo = [
        a.position.x.min(b.position.x) - pad,
        a.position.z.min(b.position.z) - pad,
    ];
    let hi = [
        a.position.x.max(b.position.x) + pad,
        a.position.z.max(b.position.z) + pad,
    ];
    let (cols, rows) = node_box(spec, lo, hi)?;
    Some((
        cols.start() / BLOCK_NODES..=cols.end() / BLOCK_NODES,
        rows.start() / BLOCK_NODES..=rows.end() / BLOCK_NODES,
    ))
}

/// Calls `visit(block, segment)` for every block each segment's box touches, segment by
/// segment in road order; `blocks_x` is the number of blocks along a row.
fn for_each_block(
    boxes: &[Option<BlockBox>],
    blocks_x: usize,
    mut visit: impl FnMut(usize, usize),
) {
    for (segment, found) in boxes.iter().enumerate() {
        let Some((cols, rows)) = found else { continue };
        for by in rows.clone() {
            for bx in cols.clone() {
                visit(by * blocks_x + bx, segment);
            }
        }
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
