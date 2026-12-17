//! Where each blend starts and ends (T-039): the entry blend runs from the end of the
//! entry taper to the body's start, the exit blend from the body's end to the start
//! of the exit taper. The editor uses these to place and drag blend points.

use super::build::{build_body, flared_half};
use super::place::{beside_track, station_of};
use super::shape::PitShapeError;
use super::shape::PitWarning;
use super::spec::{PitEnd, PitLaneSpec};
use super::taper_limit::clamped;
use crate::layout::{Layout, Pose, offset_point};

/// The `(from, to)` poses of both blends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlendEnds {
    /// From the entry taper's end to the body's start.
    pub entry: (Pose, Pose),
    /// From the body's end to the exit taper's start.
    pub exit: (Pose, Pose),
}

impl BlendEnds {
    /// The ends of the blend at `end`.
    #[must_use]
    pub fn of(&self, end: PitEnd) -> (Pose, Pose) {
        match end {
            PitEnd::Entry => self.entry,
            PitEnd::Exit => self.exit,
        }
    }
}

/// `pose` moved `offset_m` to its left (negative is right), heading unchanged.
fn shifted_left(pose: Pose, offset_m: f64) -> Pose {
    let (x, y) = offset_point(&pose, offset_m);
    Pose { x, y, ..pose }
}

/// What the whole build needs from the parts: both blends' ends, the body, and the
/// merges' distances along the main track.
pub(super) struct Parts {
    /// Both blends' ends.
    pub ends: BlendEnds,
    /// The body, laid out.
    pub body: Layout,
    /// The entry and exit merges' centreline distances, metres.
    pub merge_s: (f64, f64),
    /// The spec the lane is built from: `spec` with each taper held to the run to the body.
    pub spec: PitLaneSpec,
    /// A warning for each taper that had to be shortened (T-243).
    pub shortened: Vec<PitWarning>,
}

/// The centreline distance of the merge at `end`.
pub(super) fn merge_station(
    spec: &PitLaneSpec,
    end: PitEnd,
    ids: &[String],
    track: &Layout,
) -> Result<f64, PitShapeError> {
    let at = &spec.merge(end).at;
    station_of(at, ids, track)
        .ok_or_else(|| PitShapeError::UnknownElement(at.station.element.clone()))
}

/// The body and the blends' ends.
pub(super) fn parts(
    spec: &PitLaneSpec,
    ids: &[String],
    track: &Layout,
) -> Result<Parts, PitShapeError> {
    let body = build_body(spec, ids, track)?;
    let merge_s = (
        merge_station(spec, PitEnd::Entry, ids, track)?,
        merge_station(spec, PitEnd::Exit, ids, track)?,
    );
    let (first, last) = (body.samples[0], body.samples[body.samples.len() - 1]);
    // Tapers longer than the run to the body would overshoot it: hold them to it.
    let (spec, shortened) = clamped(spec, track, merge_s, (first.pose, last.pose));
    let (e, x) = (&spec.entry, &spec.exit);
    // The track-side pose of each blend, turned by the merge's leave angle: an entry
    // turns toward its side of the track (away from the edge), an exit arrives turning
    // back toward the track.
    let mut entry_pose = beside_track(
        track,
        merge_s.0 + e.taper_m,
        e.at.side,
        flared_half(e.taper_m, e.flare_m, e.width_m / 2.0),
    );
    entry_pose.heading += e.at.side.sign() * e.leave_deg.to_radians();
    let mut exit_pose = beside_track(
        track,
        merge_s.1 - x.taper_m,
        x.at.side,
        flared_half(x.taper_m, x.flare_m, x.width_m / 2.0),
    );
    exit_pose.heading -= x.at.side.sign() * x.leave_deg.to_radians();
    // Each blend meets the pit area `area_offset_m` to the left of its centre, so a
    // narrow road can line up with one side of a wider area.
    let ends = BlendEnds {
        entry: (entry_pose, shifted_left(first.pose, e.area_offset_m)),
        exit: (shifted_left(last.pose, x.area_offset_m), exit_pose),
    };
    Ok(Parts {
        ends,
        body,
        merge_s,
        spec,
        shortened,
    })
}

/// Both blends' ends for `spec` on the main track `track` with element ids `ids`.
///
/// # Errors
/// [`PitShapeError`] when a place names a missing element or the body cannot be built.
pub fn blend_ends(
    spec: &PitLaneSpec,
    ids: &[String],
    track: &Layout,
) -> Result<BlendEnds, PitShapeError> {
    parts(spec, ids, track).map(|p| p.ends)
}

#[cfg(test)]
mod tests;
