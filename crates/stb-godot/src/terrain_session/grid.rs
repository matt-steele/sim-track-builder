//! Grid helpers for the preview terrain: which tiles hold a grid node, the box round
//! the road, and whether a grid still covers it.

use super::{MARGIN_M, TerrainSession};
use stb_core::terrain::{GridSpec, Heightfield, RoadSample};

/// The tiles along one axis that hold node `node`: its own, and the one before
/// when it sits on their shared border. `tiles` is the tile count on that axis.
pub(super) fn tiles_holding(
    node: usize,
    cells: usize,
    tiles: usize,
) -> impl Iterator<Item = usize> {
    // Node n lies in tile n / cells; a border node also closes the previous tile.
    let own = (node / cells).min(tiles.saturating_sub(1));
    let previous = (node.is_multiple_of(cells) && node > 0).then(|| node / cells - 1);
    std::iter::once(own)
        .chain(previous.filter(|&p| p != own))
        .filter(move |&t| t < tiles)
}

/// The X/Z box round the road, widened by each sample's half width.
pub(super) fn bounds(road: &[RoadSample]) -> ([f64; 2], [f64; 2]) {
    let mut lo = [f64::MAX; 2];
    let mut hi = [f64::MIN; 2];
    for s in road {
        let (p, w) = (s.position, s.half_width_m);
        lo = [lo[0].min(p.x - w), lo[1].min(p.z - w)];
        hi = [hi[0].max(p.x + w), hi[1].max(p.z + w)];
    }
    (lo, hi)
}

/// Whether a grid covers the box `lo`..`hi` with at least half the margin to spare.
pub(super) fn covers(spec: &GridSpec, lo: [f64; 2], hi: [f64; 2]) -> bool {
    let spare = MARGIN_M / 2.0;
    let far_x = spec.origin_x + (spec.cols - 1) as f64 * spec.spacing_m;
    let far_z = spec.origin_z + (spec.rows - 1) as f64 * spec.spacing_m;
    lo[0] - spare >= spec.origin_x
        && lo[1] - spare >= spec.origin_z
        && hi[0] + spare <= far_x
        && hi[1] + spare <= far_z
}

impl TerrainSession {
    /// Tiles whose shown ground differs from `before` (all of them with no `before`).
    pub(super) fn changed_tiles(&self, before: Option<&Heightfield>) -> Vec<usize> {
        // Mark the tiles holding each changed node; nodes on a tile border belong to both.
        let (cols, rows) = self.tile_counts();
        let Some(shown) = self.shown.as_ref() else {
            return Vec::new();
        };
        let Some(before) = before else {
            return (0..cols * rows).collect();
        };
        let cells = self.tiling.tile_cells;
        let spec = shown.spec();
        let mut changed = vec![false; cols * rows];
        for row in 0..spec.rows {
            for col in 0..spec.cols {
                if before
                    .height(col, row)
                    .total_cmp(&shown.height(col, row))
                    .is_ne()
                {
                    for tr in tiles_holding(row, cells, rows) {
                        for tc in tiles_holding(col, cells, cols) {
                            changed[tr * cols + tc] = true;
                        }
                    }
                }
            }
        }
        (0..changed.len()).filter(|&i| changed[i]).collect()
    }
}
