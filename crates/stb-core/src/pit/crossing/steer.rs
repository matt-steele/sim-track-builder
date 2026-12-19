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

/// What a trial Leave angle did to a crossing.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Trial {
    /// The lane could not be built with it: try another.
    Unbuildable,
    /// The lane has no crossing at that end any more.
    NoCrossing,
    /// The crossing's acute angle with the track, degrees.
    Angle(f64),
}

impl Trial {
    /// Whether the trial leaves no crossing that is too shallow.
    fn is_square(self) -> bool {
        match self {
            Self::Unbuildable => false,
            Self::NoCrossing => true,
            Self::Angle(a) => a >= MIN_CROSSING_ANGLE_DEG,
        }
    }
}

/// How `spec` built on `track` crosses at `end`.
fn trial(spec: &PitLaneSpec, ids: &[String], track: &Layout, end: PitEnd) -> Trial {
    // Step 1: build the lane as this spec would have it.
    let Ok(shape) = build_plain(spec, ids, track) else {
        return Trial::Unbuildable;
    };
    // Step 2: the angle of the crossing at that end, if there is one.
    shape
        .crossings
        .iter()
        .find(|c| c.end == end)
        .map_or(Trial::NoCrossing, |c| {
            Trial::Angle(place_of(&shape.samples, c, track).angle_deg)
        })
}

/// The smallest Leave angle for `end`, from its current one up to the allowed
/// maximum, on a grid of [`LEAVE_STEP_DEG`], that leaves no crossing shallower than
/// [`MIN_CROSSING_ANGLE_DEG`], or `None` when even the maximum does not. A trial
/// that cannot be built counts as not square. A larger Leave angle only ever turns
/// the crossing squarer, so the grid is bisected (a handful of builds per edit,
/// not one per degree).
#[must_use]
pub fn steering_leave_deg(
    spec: &PitLaneSpec,
    ids: &[String],
    track: &Layout,
    end: PitEnd,
) -> Option<f64> {
    let start = spec.merge(end).leave_deg;
    let mut candidate = spec.clone();
    let mut square_at = |leave: f64| {
        candidate.merge_mut(end).leave_deg = leave;
        trial(&candidate, ids, track, end).is_square()
    };
    // Step 1: the grid of whole steps from the current angle to the maximum.
    let top = *LEAVE_RANGE_DEG.end();
    let steps = ((top - start) / LEAVE_STEP_DEG).floor().max(0.0);
    let at = |n: f64| start + n * LEAVE_STEP_DEG;
    // Step 2: nothing on the grid is enough when its top is not.
    if !square_at(at(steps)) {
        return None;
    }
    // Step 3: bisect for the first step that is, keeping `high` always square.
    let (mut low, mut high) = (-1.0_f64, steps);
    while high - low > 1.0 {
        let mid = f64::midpoint(low, high).floor();
        if square_at(at(mid)) {
            high = mid;
        } else {
            low = mid;
        }
    }
    Some(at(high))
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
