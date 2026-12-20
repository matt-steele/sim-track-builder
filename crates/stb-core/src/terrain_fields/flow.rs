//! D8 flow accumulation: how many nodes drain through each node.
//!
//! Pits are filled first with a priority flood (Barnes), so water always finds the grid
//! edge, and the flood's own order doubles as the order to add up the catchments in.
//! The grid edge is the outlet.

use super::Field;
use crate::terrain::Heightfield;
use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

/// The eight neighbours as (column step, row step).
const NEIGHBOURS: [(isize, isize); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];
/// Receiver of a node that drains off the grid.
const OUTLET: usize = usize::MAX;

/// A height that sorts totally, so it can sit in a heap.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Level(f64);

impl Eq for Level {}

impl PartialOrd for Level {
    /// Defers to [`Ord`].
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Level {
    /// Orders by [`f64::total_cmp`].
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

/// The flooded ground: each node's filled height, where it drains to, and the order the
/// flood reached nodes in (lowest first).
struct Flooded {
    /// Filled height per node.
    level: Vec<f64>,
    /// Node each node drains to, or [`OUTLET`].
    receiver: Vec<usize>,
    /// Nodes in the order they were reached; a node always follows its receiver.
    order: Vec<usize>,
}

/// The nodes next to `index` on a grid `cols` by `rows`, in [`NEIGHBOURS`] order.
fn neighbours(index: usize, cols: usize, rows: usize) -> impl Iterator<Item = usize> {
    let (col, row) = (index % cols, index / cols);
    NEIGHBOURS.into_iter().filter_map(move |(dc, dr)| {
        let c = col.checked_add_signed(dc).filter(|c| *c < cols)?;
        let r = row.checked_add_signed(dr).filter(|r| *r < rows)?;
        Some(r * cols + c)
    })
}

/// Floods the grid from its edge inward, raising pits to their spill height.
fn flood(ground: &Heightfield) -> Flooded {
    // Seed every edge node, then always take the lowest node waiting.
    let spec = ground.spec();
    let (cols, rows) = (spec.cols, spec.rows);
    let height = |i: usize| ground.height(i % cols, i / cols);
    let mut flooded = Flooded {
        level: (0..cols * rows).map(height).collect(),
        receiver: vec![OUTLET; cols * rows],
        order: Vec::with_capacity(cols * rows),
    };
    let mut queued = vec![false; cols * rows];
    let mut heap = BinaryHeap::new();
    for (i, seen) in queued.iter_mut().enumerate() {
        let (col, row) = (i % cols, i / cols);
        if col == 0 || row == 0 || col == cols - 1 || row == rows - 1 {
            *seen = true;
            heap.push(Reverse((Level(flooded.level[i]), i)));
        }
    }
    while let Some(Reverse((Level(here), i))) = heap.pop() {
        flooded.order.push(i);
        for n in neighbours(i, cols, rows) {
            if queued[n] {
                continue;
            }
            // A neighbour lower than this node is a pit: it fills to this node's height
            // and drains to it.
            queued[n] = true;
            flooded.level[n] = flooded.level[n].max(here);
            flooded.receiver[n] = i;
            heap.push(Reverse((Level(flooded.level[n]), n)));
        }
    }
    flooded
}

/// Points each node at its steepest downhill neighbour on the filled ground, keeping the
/// flood's choice where nothing is strictly lower (flats).
fn steepest(flooded: &mut Flooded, cols: usize, rows: usize, spacing_m: f64) {
    // Drop per metre to each neighbour; diagonals are sqrt(2) further away.
    for i in 0..cols * rows {
        let mut best = None;
        let mut best_drop = 0.0;
        for n in neighbours(i, cols, rows) {
            let diagonal = i % cols != n % cols && i / cols != n / cols;
            let run = spacing_m
                * if diagonal {
                    std::f64::consts::SQRT_2
                } else {
                    1.0
                };
            let drop = (flooded.level[i] - flooded.level[n]) / run;
            if drop > best_drop {
                (best, best_drop) = (Some(n), drop);
            }
        }
        if let Some(n) = best {
            flooded.receiver[i] = n;
        }
    }
}

/// How many nodes drain through each node, itself included: a node's own cell plus every
/// cell upstream of it (D8, after filling pits).
#[must_use]
pub fn flow_accumulation(ground: &Heightfield) -> Field {
    // Flood, aim every node downhill, then add catchments from the highest node down.
    let spec = *ground.spec();
    let mut flooded = flood(ground);
    steepest(&mut flooded, spec.cols, spec.rows, spec.spacing_m);
    let mut total = vec![1.0_f32; spec.cols * spec.rows];
    for &i in flooded.order.iter().rev() {
        let to = flooded.receiver[i];
        if to != OUTLET {
            total[to] += total[i];
        }
    }
    Field::new(spec, total)
}

#[cfg(test)]
mod tests;
