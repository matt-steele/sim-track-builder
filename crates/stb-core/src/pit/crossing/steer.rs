//! Steering a shallow crossing (T-214): the smallest Leave angle that turns a
//! crossing that meets the track too nearly along it into a square-enough one, so
//! the warning can name a number instead of only a direction.

use super::{MIN_CROSSING_ANGLE_DEG, place_of};
use crate::layout::Layout;
use crate::pit::assemble::build_plain;
use crate::pit::check::LEAVE_RANGE_DEG;
use crate::pit::shape::{PitShape, PitWarning};
use crate::pit::spec::{PitEnd, PitLaneSpec};

/// How much the Leave angle is raised between tries, degrees.
pub const LEAVE_STEP_DEG: f64 = 1.0;

/// The crossing angle of `end`'s crossing in `spec` built on `track`, degrees, or
/// `None` when the lane cannot be built or has no crossing at that end.
fn crossing_angle_deg(
    spec: &PitLaneSpec,
    ids: &[String],
    track: &Layout,
    end: PitEnd,
) -> Option<f64> {
    // Step 1: build the lane as this spec would have it.
    let shape = build_plain(spec, ids, track).ok()?;
    // Step 2: the angle of the crossing at that end, if there is one.
    let c = shape.crossings.iter().find(|c| c.end == end)?;
    Some(place_of(&shape.samples, c, track).angle_deg)
}

/// The smallest Leave angle for `end`, from its current one up to the allowed
/// maximum in [`LEAVE_STEP_DEG`] steps, that gives a crossing of at least
/// [`MIN_CROSSING_ANGLE_DEG`], or `None` when none does.
#[must_use]
pub fn steering_leave_deg(
    spec: &PitLaneSpec,
    ids: &[String],
    track: &Layout,
    end: PitEnd,
) -> Option<f64> {
    let mut trial = spec.clone();
    let mut leave = spec.merge(end).leave_deg;
    // Step 1: raise the angle a step at a time until the crossing is square enough.
    while leave <= *LEAVE_RANGE_DEG.end() {
        trial.merge_mut(end).leave_deg = leave;
        let angle = crossing_angle_deg(&trial, ids, track, end)?;
        if angle >= MIN_CROSSING_ANGLE_DEG {
            return Some(leave);
        }
        leave += LEAVE_STEP_DEG;
    }
    // Step 2: no allowed angle is enough.
    None
}

/// Fills in `steer_leave_deg` on each of `shape`'s shallow-crossing warnings.
pub fn steer_shallow(shape: &mut PitShape, spec: &PitLaneSpec, ids: &[String], track: &Layout) {
    for warning in &mut shape.warnings {
        if let PitWarning::ShallowCrossing {
            end,
            steer_leave_deg,
            ..
        } = warning
        {
            *steer_leave_deg = steering_leave_deg(spec, ids, track, *end);
        }
    }
}

#[cfg(test)]
mod tests;
