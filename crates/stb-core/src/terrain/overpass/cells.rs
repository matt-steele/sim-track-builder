//! The road's segments bucketed by plan cell, so a sample finds the stretches near it
//! without comparing against the whole road.

use std::collections::HashMap;

use super::MAX_SPAN_REACH_M;
use crate::terrain::conform::RoadSample;

/// Side of the cells the road's segments are bucketed into, metres.
const CELL_M: f64 = 32.0;

/// The road's segments bucketed by plan cell, each in every cell its box, padded by
/// the widest reach a deck can have over it, touches.
pub(super) struct Cells {
    /// Per cell, the segments near it.
    cells: HashMap<(i64, i64), Vec<usize>>,
}

impl Cells {
    /// Buckets the segments of `samples`.
    pub(super) fn new(samples: &[RoadSample]) -> Self {
        // The widest reach: two of the widest half-widths and the longest fall.
        let widest = samples.iter().map(|s| s.half_width_m).fold(0.0, f64::max);
        let pad = 2.0 * widest + MAX_SPAN_REACH_M;
        let mut cells: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for (k, pair) in samples.windows(2).enumerate() {
            let (a, b) = (pair[0].position, pair[1].position);
            let lo = cell_of(a.x.min(b.x) - pad, a.z.min(b.z) - pad);
            let hi = cell_of(a.x.max(b.x) + pad, a.z.max(b.z) + pad);
            for cx in lo.0..=hi.0 {
                for cz in lo.1..=hi.1 {
                    cells.entry((cx, cz)).or_default().push(k);
                }
            }
        }
        Self { cells }
    }

    /// The segments that may pass near `sample`.
    pub(super) fn near(&self, sample: &RoadSample) -> impl Iterator<Item = usize> + '_ {
        let key = cell_of(sample.position.x, sample.position.z);
        self.cells.get(&key).into_iter().flatten().copied()
    }
}

/// The cell holding plan point (`x`, `z`).
pub(super) fn cell_of(x: f64, z: f64) -> (i64, i64) {
    // Truncation to whole cells is the point; track coordinates fit easily.
    ((x / CELL_M).floor() as i64, (z / CELL_M).floor() as i64)
}
