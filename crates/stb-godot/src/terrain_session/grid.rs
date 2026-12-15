//! Grid helpers for the preview terrain: which tiles hold a grid node, the box round
//! the road, and whether a grid still covers it.

use super::MARGIN_M;
use stb_core::terrain::{GridSpec, RoadSample};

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
