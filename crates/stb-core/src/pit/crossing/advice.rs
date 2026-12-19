//! Where a crossing lies and how to fix it (T-195, T-214): the place on the lap a
//! warning names, the angle the lane meets the track at, and the lowest bridge that
//! would still fit the room the ramps have.

use super::{Crossing, ramp_length_m};
use crate::layout::Layout;
use crate::pit::check::{CLEARANCE_RANGE_M, CLEARANCE_STEP_M};
use crate::pit::shape::PitSample;

/// Crossing angles under this many degrees are warned about: the bridge is long, the
/// ramps hard to fit, and the lane meets the track nearly along it (T-214).
pub const MIN_CROSSING_ANGLE_DEG: f64 = 20.0;

/// Where a crossing is, in the terms a warning gives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// Distance round the lap to the crossing's middle, metres.
    pub track_s: f64,
    /// The acute angle between the lane and the track there, degrees (0 to 90).
    pub angle_deg: f64,
}

/// The place of `crossing`'s middle sample on `track`.
#[must_use]
pub fn place_of(samples: &[PitSample], crossing: &Crossing, track: &Layout) -> Place {
    // Step 1: the lane's pose halfway along the stretch over the road.
    let mid = &samples[usize::midpoint(crossing.first, crossing.last)];
    // Step 2: where that is on the lap, and which way the track runs there.
    let (track_s, _) = track.position_of(mid.pose.x, mid.pose.y, None);
    let along = track.track_at(track_s).pose.heading;
    // Step 3: the acute angle between the two headings.
    let turn = crate::pit::wrap_angle(mid.pose.heading - along).abs();
    let acute = turn.min(std::f64::consts::PI - turn);
    Place {
        track_s,
        angle_deg: acute.to_degrees(),
    }
}

/// The tallest bridge height the editor's slider can be set to whose ramps still fit
/// `room_m` metres (rounded down to the slider's step, capped at the tallest allowed),
/// or `None` when even the lowest allowed bridge needs more room than there is (the
/// lane has to move instead).
#[must_use]
pub fn fitting_clearance_m(room_m: f64) -> Option<f64> {
    // Step 1: the clearance whose ramps are exactly `room_m` long (taller needs more room).
    let fits = room_m / ramp_length_m(1.0);
    // Step 2: round down to a slider step, since rounding up would not fit.
    let stepped = (fits / CLEARANCE_STEP_M).floor() * CLEARANCE_STEP_M;
    // Step 3: only offer it when the allowed range reaches it, and never above the range.
    (stepped >= *CLEARANCE_RANGE_M.start()).then(|| stepped.min(*CLEARANCE_RANGE_M.end()))
}

#[cfg(test)]
mod tests;
