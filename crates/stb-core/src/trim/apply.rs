//! Putting trims onto a built layout's samples.

use super::profile::TrimProfile;
use super::spec::EdgeTrim;
use crate::layout::{Layout, MIN_WIDTH_M, station_s};
use crate::pit::Side;

/// Sets every sample's edge trims on `layout` from `trims` (whose stations are on the
/// elements `ids`); a trim on an element not in `ids` is skipped. No trims clear them.
/// An edge never comes closer to the centreline than half the least road width.
pub fn apply_edge_trims(layout: &mut Layout, ids: &[String], trims: &[EdgeTrim]) {
    // Step 1: each edge's profile from its points' distances.
    let profile = |side: Side| {
        let points: Vec<(f64, f64)> = trims
            .iter()
            .filter(|t| t.side == side)
            .filter_map(|t| Some((station_s(&t.station, ids, layout)?, t.trim_m)))
            .collect();
        TrimProfile::new(&points, layout.length_m, layout.closed)
    };
    let (left, right) = (profile(Side::Left), profile(Side::Right));
    // Step 2: each sample's trims, held so the road keeps a least width.
    let least = MIN_WIDTH_M / 2.0;
    for sample in &mut layout.samples {
        sample.trim_left = left.at(sample.s).max(least - sample.half_width);
        sample.trim_right = right.at(sample.s).max(least - sample.half_width);
    }
}

#[cfg(test)]
mod tests;
