//! A uniform grid over a layout's samples, so finding the sample nearest a plan
//! point touches a few cells instead of every sample (T-029, MESH-5).
//!
//! Export asks "where on the track is this point?" for every boundary sample of
//! every area and many land vertices. A 5 km lap has 20,000 samples at 0.25 m, so
//! a straight scan per question made those lookups a third of the export's time.
//!
//! The grid gives exactly the answer of the straight scan: the sample with the
//! smallest squared distance, and of equally near samples the one with the lowest
//! index. It is built once per layout, on first use (see [`NearestCache`]).

use std::cmp::Ordering;
use std::fmt;
use std::sync::OnceLock;

use super::build::LayoutSample;

/// Smallest cell edge, metres: a few metres of track (a dozen samples) per cell.
pub const MIN_CELL_M: f64 = 8.0;
/// Most cells a grid may have, which bounds its memory for very spread-out layouts.
pub const MAX_CELLS: usize = 1 << 16;
/// Share of a cell taken off the search's stopping distance, so rounding in where a
/// sample was bucketed can never hide a nearer sample.
const EDGE_SLACK: f64 = 1e-9;

/// Sample indices bucketed by grid cell (compressed rows: cell `c` holds
/// `items[starts[c]..starts[c + 1]]`, in ascending sample order).
#[derive(Debug, Clone, PartialEq)]
pub struct SampleGrid {
    /// Plan position of the grid's lower-left corner, metres.
    origin: (f64, f64),
    /// Edge of one square cell, metres.
    cell_m: f64,
    /// Cells across (x) and up (y).
    size: (usize, usize),
    /// Where each cell's run starts in `items`, plus one end marker.
    starts: Vec<usize>,
    /// Sample indices, grouped by cell.
    items: Vec<usize>,
}

impl SampleGrid {
    /// Buckets `samples` by position. `None` when there are no samples or a
    /// position is not finite, in which case callers scan instead.
    #[must_use]
    pub fn build(samples: &[LayoutSample]) -> Option<Self> {
        // Step 1: the samples' bounding box; give up on an empty or broken layout.
        let (min, max) = bounds(samples)?;
        let span = (max.0 - min.0, max.1 - min.1);
        // Step 2: cells of at least MIN_CELL_M, grown until there are at most MAX_CELLS.
        let mut cell_m = MIN_CELL_M.max((span.0 * span.1 / MAX_CELLS as f64).sqrt());
        let count = |extent: f64, cell: f64| (extent / cell).floor() as usize + 1;
        while count(span.0, cell_m) * count(span.1, cell_m) > MAX_CELLS {
            cell_m *= 2.0;
        }
        let size = (count(span.0, cell_m), count(span.1, cell_m));
        let mut grid = Self {
            origin: min,
            cell_m,
            size,
            starts: vec![0; size.0 * size.1 + 1],
            items: vec![0; samples.len()],
        };
        grid.fill(samples);
        Some(grid)
    }

    /// Counting sort of the samples into their cells, keeping sample order in each.
    fn fill(&mut self, samples: &[LayoutSample]) {
        // Step 1: count each cell's samples, one slot ahead, then turn counts into starts.
        let cells: Vec<usize> = samples
            .iter()
            .map(|s| self.cell_of(s.pose.x, s.pose.y))
            .collect();
        for &c in &cells {
            self.starts[c + 1] += 1;
        }
        for c in 1..self.starts.len() {
            self.starts[c] += self.starts[c - 1];
        }
        // Step 2: place each index at its cell's next free slot (ascending, as scanned).
        let mut next = self.starts.clone();
        for (index, &c) in cells.iter().enumerate() {
            self.items[next[c]] = index;
            next[c] += 1;
        }
    }

    /// The column and row holding plan point `(x, y)`, clamped onto the grid.
    fn column_row(&self, x: f64, y: f64) -> (usize, usize) {
        let along = |v: f64, origin: f64, cells: usize| {
            (((v - origin) / self.cell_m).floor().max(0.0) as usize).min(cells - 1)
        };
        (
            along(x, self.origin.0, self.size.0),
            along(y, self.origin.1, self.size.1),
        )
    }

    /// The flat cell index holding plan point `(x, y)`, clamped onto the grid.
    fn cell_of(&self, x: f64, y: f64) -> usize {
        let (column, row) = self.column_row(x, y);
        row * self.size.0 + column
    }

    /// The index of the sample nearest plan point `(x, y)`: the smallest squared
    /// distance, and the lowest index among equals, exactly as a straight scan finds.
    /// `None` for a point that is not finite (callers scan instead).
    #[must_use]
    pub fn nearest(&self, samples: &[LayoutSample], x: f64, y: f64) -> Option<usize> {
        if !(x.is_finite() && y.is_finite()) {
            return None;
        }
        let centre = self.column_row(x, y);
        let mut best: Option<(f64, usize)> = None;
        // Search square rings of cells outward until nothing unseen can be nearer.
        for ring in 0.. {
            self.visit_ring(centre, ring, |cell| {
                for &index in &self.items[self.starts[cell]..self.starts[cell + 1]] {
                    // The same squared distance as the straight scan, so ties match too.
                    let p = samples[index].pose;
                    let d = (x - p.x).powi(2) + (y - p.y).powi(2);
                    let nearer = |(bd, bi): (f64, usize)| match d.total_cmp(&bd) {
                        Ordering::Less => true,
                        Ordering::Equal => index < bi,
                        Ordering::Greater => false,
                    };
                    if best.is_none_or(nearer) {
                        best = Some((d, index));
                    }
                }
            });
            match self.unseen_bound(centre, ring, x, y) {
                // Every cell is seen, or every unseen one is strictly farther.
                None => break,
                Some(bound) if best.is_some_and(|(bd, _)| bd < bound * bound) => break,
                Some(_) => {}
            }
        }
        best.map(|(_, index)| index)
    }

    /// Calls `visit` with the flat index of each cell exactly `ring` cells from
    /// `centre` (Chebyshev distance), clipped to the grid.
    fn visit_ring(&self, centre: (usize, usize), ring: usize, mut visit: impl FnMut(usize)) {
        let ((c0, c1), (r0, r1)) = self.block(centre, ring);
        for row in r0..=r1 {
            let cell = |column: usize| row * self.size.0 + column;
            if row.abs_diff(centre.1) == ring {
                // A top or bottom row of the ring: every column in it is new.
                (c0..=c1).for_each(|column| visit(cell(column)));
            } else {
                // A middle row: only its two ends are on the ring (when not clipped away).
                if centre.0 - c0 == ring {
                    visit(cell(c0));
                }
                if c1 - centre.0 == ring && ring > 0 {
                    visit(cell(c1));
                }
            }
        }
    }

    /// The column and row ranges (inclusive) of the cells within `ring` of `centre`, clipped.
    fn block(&self, centre: (usize, usize), ring: usize) -> ((usize, usize), (usize, usize)) {
        let clip = |c: usize, cells: usize| (c.saturating_sub(ring), (c + ring).min(cells - 1));
        (clip(centre.0, self.size.0), clip(centre.1, self.size.1))
    }

    /// A lower bound on the distance from `(x, y)` to any cell outside the block of
    /// rings up to `ring`, or `None` when that block already covers the whole grid.
    fn unseen_bound(&self, centre: (usize, usize), ring: usize, x: f64, y: f64) -> Option<f64> {
        let ((c0, c1), (r0, r1)) = self.block(centre, ring);
        let edge = |cells: usize, origin: f64| origin + cells as f64 * self.cell_m;
        // Every unseen cell lies past one of the block's sides that is not the grid's edge.
        let mut sides = Vec::with_capacity(4);
        if c0 > 0 {
            sides.push(x - edge(c0, self.origin.0));
        }
        if c1 + 1 < self.size.0 {
            sides.push(edge(c1 + 1, self.origin.0) - x);
        }
        if r0 > 0 {
            sides.push(y - edge(r0, self.origin.1));
        }
        if r1 + 1 < self.size.1 {
            sides.push(edge(r1 + 1, self.origin.1) - y);
        }
        // A hair of slack covers rounding between a cell's edge and how samples were bucketed.
        let slack = self.cell_m * EDGE_SLACK;
        sides
            .into_iter()
            .map(|d| (d - slack).max(0.0))
            .reduce(f64::min)
    }
}

/// The lower-left and upper-right corners round every sample position, or `None`
/// for no samples or a position that is not finite.
fn bounds(samples: &[LayoutSample]) -> Option<((f64, f64), (f64, f64))> {
    let first = samples.first()?.pose;
    let mut min = (first.x, first.y);
    let mut max = min;
    for s in samples {
        let (x, y) = (s.pose.x, s.pose.y);
        if !(x.is_finite() && y.is_finite()) {
            return None;
        }
        min = (min.0.min(x), min.1.min(y));
        max = (max.0.max(x), max.1.max(y));
    }
    Some((min, max))
}

/// A layout's [`SampleGrid`], built on first use and kept with the layout.
///
/// A layout's samples are fixed once it is built, so the grid never goes stale.
/// Cloning a layout starts the copy with an empty cache (the copy may be changed
/// before it is used), and the cache never affects equality.
#[derive(Default)]
pub struct NearestCache(OnceLock<Option<SampleGrid>>);

impl NearestCache {
    /// The grid for `samples`, building it on the first call.
    pub fn grid(&self, samples: &[LayoutSample]) -> Option<&SampleGrid> {
        self.0.get_or_init(|| SampleGrid::build(samples)).as_ref()
    }
}

impl Clone for NearestCache {
    /// An empty cache: the copy builds its own grid when first asked.
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl PartialEq for NearestCache {
    /// Always equal: the cache is derived from the samples, which are compared instead.
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl fmt::Debug for NearestCache {
    /// Says only whether the grid is built, not its contents.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = if self.0.get().is_some() {
            "built"
        } else {
            "empty"
        };
        write!(f, "NearestCache({state})")
    }
}

#[cfg(test)]
mod tests;
