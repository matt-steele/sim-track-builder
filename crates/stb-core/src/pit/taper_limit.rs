//! How long a merge's edge taper may be (T-243). The taper hugs the track edge from the
//! merge toward the pit body; one longer than the run to the body would overshoot it, the
//! lane would double back and the ground would not meet (T-240). So a longer taper is
//! shortened to the run, less a blend's minimum length, and the lane says so.

use super::check::MAX_MERGE_TAPER_M;
use super::shape::PitWarning;
use super::spec::{PitEnd, PitLaneSpec};
use crate::layout::{Layout, Pose};

/// The shortest run left for a blend between the end of the taper and the pit body, metres.
pub const MIN_BLEND_RUN_M: f64 = 20.0;

/// Which way along the track a merge's taper runs toward the pit body: forward for an
/// entry, backward for an exit.
const fn direction(end: PitEnd) -> f64 {
    match end {
        PitEnd::Entry => 1.0,
        PitEnd::Exit => -1.0,
    }
}

/// How far along the track, toward the body, the body's near end `body` lies from the
/// merge at distance `merge_s`, metres; zero or negative when it lies behind the merge.
fn run_to_body_m(track: &Layout, end: PitEnd, merge_s: f64, body: Pose) -> f64 {
    // Step 1: the body end's place on the track, looked for near the merge only so a
    // track that passes close by elsewhere is not mistaken for it.
    let (s, _) = track.position_near(body.x, body.y, merge_s, MAX_MERGE_TAPER_M);
    // Step 2: the signed distance toward the body, wrapped onto the nearer way round a circuit.
    let mut run = direction(end) * (s - merge_s);
    if track.closed && track.length_m > 0.0 {
        let half = track.length_m / 2.0;
        run = (run + half).rem_euclid(track.length_m) - half;
    }
    run
}

/// The longest taper the merge at `end` may have, metres: the run to the body less the
/// blend's minimum, or `None` when the body is not ahead of the merge (nothing to overshoot).
fn limit_m(track: &Layout, end: PitEnd, merge_s: f64, body: Pose) -> Option<f64> {
    let run = run_to_body_m(track, end, merge_s, body);
    (run > 0.0).then(|| (run - MIN_BLEND_RUN_M).max(0.0))
}

/// `spec` with each taper held to the run to the body, and a warning for each one cut.
/// `merge_s` are the entry and exit merges' distances, `body` the body's first and last poses.
#[must_use]
pub fn clamped(
    spec: &PitLaneSpec,
    track: &Layout,
    merge_s: (f64, f64),
    body: (Pose, Pose),
) -> (PitLaneSpec, Vec<PitWarning>) {
    let mut clamped = spec.clone();
    let mut warnings = Vec::new();
    for (end, s, pose) in [
        (PitEnd::Entry, merge_s.0, body.0),
        (PitEnd::Exit, merge_s.1, body.1),
    ] {
        let Some(limit_m) = limit_m(track, end, s, pose) else {
            continue;
        };
        let merge = clamped.merge_mut(end);
        if merge.taper_m > limit_m {
            warnings.push(PitWarning::TaperShortened {
                end,
                asked_m: merge.taper_m,
                used_m: limit_m,
            });
            merge.taper_m = limit_m;
        }
    }
    (clamped, warnings)
}

#[cfg(test)]
mod tests;
