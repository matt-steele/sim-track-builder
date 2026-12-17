//! The warning for a pit lane drawn on a straight too short for it (T-261): a lane
//! made of an entry, a body and an exit needs room along the road, and on a very short
//! straight it ends up several times longer than the straight it sits beside.

use super::fitted::straight_run;
use super::shape::PitWarning;
use super::spec::PitLaneSpec;
use crate::layout::{Layout, TrackSpec};

/// A lane may be this many times longer than its straight before it is flagged. A lane
/// fitted to its straight is a little longer than the body (the blends step sideways),
/// so this leaves room for that.
pub const SHORT_STRAIGHT_RATIO: f64 = 1.25;

/// The warning for `spec` built `lane_m` long beside `layout` (built from `track`, element
/// ids `ids`), or `None` when its straight (see [`super::straight_run`]) is long enough or
/// the anchor's element is unknown.
#[must_use]
pub fn short_straight_warning(
    spec: &PitLaneSpec,
    track: &TrackSpec,
    ids: &[String],
    layout: &Layout,
    lane_m: f64,
) -> Option<PitWarning> {
    // Step 1: the main element the body is anchored on.
    let index = ids
        .iter()
        .position(|id| *id == spec.anchor.at.station.element)?;
    // Step 2: the length of the straight round it, and the lane's against it.
    let (from, to) = straight_run(track, layout, index);
    let straight_m = to - from;
    (lane_m > straight_m * SHORT_STRAIGHT_RATIO)
        .then_some(PitWarning::ShortStraight { straight_m, lane_m })
}

#[cfg(test)]
mod tests;
