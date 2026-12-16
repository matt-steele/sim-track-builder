//! A grid over a curve's run boxes, so a ground node looks only at the runs whose boxes
//! cover its cell instead of every run of a long curve.

use std::collections::HashMap;

use super::PlanBox;
use crate::layout::PlanPoint;

/// Smallest grid cell, metres: below this a short reach would spread one run over many
/// cells for no gain.
pub(super) const MIN_CELL_M: f64 = 32.0;

/// Which runs' boxes touch each grid cell.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct RunIndex {
    /// Side of a cell, metres.
    cell_m: f64,
    /// The runs whose boxes touch each cell, by cell.
    cells: HashMap<(i64, i64), Vec<usize>>,
}

impl RunIndex {
    /// The index of `boxes` (one per run) on cells `cell_m` wide (at least [`MIN_CELL_M`]).
    pub(super) fn new(boxes: &[PlanBox], cell_m: f64) -> Self {
        // Each run goes into every cell its box touches.
        let cell_m = cell_m.max(MIN_CELL_M);
        let mut cells: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for (run, b) in boxes.iter().enumerate() {
            let [x0, y0, x1, y1] = b.0;
            let (lo, hi) = (cell_of((x0, y0), cell_m), cell_of((x1, y1), cell_m));
            for cx in lo.0..=hi.0 {
                for cy in lo.1..=hi.1 {
                    cells.entry((cx, cy)).or_default().push(run);
                }
            }
        }
        Self { cell_m, cells }
    }

    /// The runs whose boxes may hold `p` (none when its cell is empty).
    pub(super) fn runs_at(&self, p: PlanPoint) -> &[usize] {
        self.cells
            .get(&cell_of(p, self.cell_m))
            .map_or(&[], Vec::as_slice)
    }
}

/// The cell holding `p` on cells `cell_m` wide.
fn cell_of(p: PlanPoint, cell_m: f64) -> (i64, i64) {
    // Coordinates are within ±50 km, so the cell numbers always fit.
    #[allow(
        clippy::cast_possible_truncation,
        reason = "positions are checked to lie within 50 km of the origin"
    )]
    let cell = |v: f64| (v / cell_m).floor() as i64;
    (cell(p.0), cell(p.1))
}

#[cfg(test)]
mod tests;
