//! A flare longer than the taper (T-224): the lane keeps opening out along its blend.
//!
//! A merge's taper runs along the track edge and its flare opens the lane from a point
//! to its full width. The flare used to stop where the taper did, so a long flare did
//! nothing once it passed a short taper. Now the stretch of blend after the taper keeps
//! opening, measured along the lane from the merge, until the flare is spent.

use std::ops::Range;

use super::build::{Raw, flared_half, running};
use crate::layout::{PlanPoint, smootherstep};

/// Narrows the `rows` of `raw` (a blend) to the flare still to run there.
///
/// `from_merge_m` gives each row's running distance from its merge, `flare_m` is the
/// merge's flare and `road_half` the half width its road would have without it. A row
/// the flare has passed keeps its width; a road with no width is left alone.
pub(super) fn narrow_by_flare(
    raw: &mut [Raw],
    rows: Range<usize>,
    from_merge_m: impl Fn(usize) -> f64,
    (flare_m, road_half): (f64, f64),
    far_sign: f64,
) {
    // Step 1: nothing to do without a flare or a width to scale.
    if flare_m <= 0.0 || road_half <= 0.0 {
        return;
    }
    // Step 2: the blend's span from the merge; the flare must be spent by its far end,
    // where the lane meets the pit area at full width, so it is eased out by then.
    let dists: Vec<f64> = rows.clone().map(&from_merge_m).collect();
    let near = dists.iter().copied().fold(f64::INFINITY, f64::min);
    let far = dists.iter().copied().fold(0.0, f64::max);
    // Step 3: the width each row has, scaled by how open the flare is at its distance.
    let halves: Vec<f64> = rows
        .clone()
        .zip(&dists)
        .map(|(i, &d)| {
            let open = flared_half(d, flare_m, road_half) / road_half;
            let done = if far > near {
                smootherstep((d - near) / (far - near))
            } else {
                1.0
            };
            raw[i].half_width * (open + (1.0 - open) * done)
        })
        .collect();
    // Step 4: the width at the blend's near end; the near edge keeps to the path it
    // would have at that width, and only the far edge opens beyond it.
    let nearest = dists.iter().position(|&d| d <= near).unwrap_or(0);
    let h0 = halves[nearest];
    let ahead: Vec<PlanPoint> = raw.iter().map(|r| r.at).collect();
    let last = ahead.len() - 1;
    for (k, i) in rows.enumerate() {
        let done = if far > near {
            smootherstep((dists[k] - near) / (far - near))
        } else {
            1.0
        };
        let (before, after) = (ahead[i.saturating_sub(1)], ahead[(i + 1).min(last)]);
        let heading = (after.1 - before.1).atan2(after.0 - before.0);
        let shift = far_sign * (halves[k] - h0) * (1.0 - done);
        raw[i].at = (
            raw[i].at.0 - heading.sin() * shift,
            raw[i].at.1 + heading.cos() * shift,
        );
        raw[i].half_width = halves[k];
    }
}

/// Each row's running distance from the lane's start (the entry merge), metres.
pub(super) fn from_start(raw: &[Raw]) -> Vec<f64> {
    running(raw)
}

/// Each row's running distance from the lane's end (the exit merge), metres.
pub(super) fn from_end(raw: &[Raw]) -> Vec<f64> {
    let along = running(raw);
    let total = along[along.len() - 1];
    along.iter().map(|s| total - s).collect()
}

#[cfg(test)]
mod tests;
