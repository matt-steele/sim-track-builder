//! Where a pit lane crosses the track (T-086): the stretches of its samples that lie
//! over the main road, found in plan where the lane's centre passes from one side of
//! the track to the other, and whether each has room to climb over it.
//!
//! The lane's ends always meet the track at grade, so the samples that run beside or
//! on the road from either end (the merge's taper and the blend until it draws clear)
//! stay on the ground, and so does the pit body with its boxes. A crossing's ramps
//! must fit between those and the crossing, or the lane cannot be exported.

pub use advice::{MIN_CROSSING_ANGLE_DEG, fitting_clearance_m, place_of};

use super::shape::{PitPart, PitSample, PitWarning};
use super::spec::{PitEnd, PitLaneSpec};
use crate::layout::Layout;
use crate::terrain::SPAN_SHOULDER_M;

mod advice;
mod steer;

pub use steer::steer_shallow;

/// Steepest grade of a crossing's ramps (rise over run).
pub const MAX_RAMP_GRADE: f64 = 0.10;
/// The steepest slope of a smoothstep ramp as a multiple of its mean slope, so a ramp
/// eased in and out is this much longer than a straight one of the same steepest grade.
pub const RAMP_EASE_FACTOR: f64 = 1.5;
/// Ground beyond the main road's edge that a crossing also spans, metres: the same
/// shoulder the terrain keeps beside a road under a bridge.
pub const CROSSING_MARGIN_M: f64 = SPAN_SHOULDER_M;

/// A stretch of the lane over the main road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crossing {
    /// The merge whose road crosses.
    pub end: PitEnd,
    /// The first sample over the road (with its margin).
    pub first: usize,
    /// The last sample over the road.
    pub last: usize,
    /// How far the lane's surface stands over the road's, metres.
    pub clearance_m: f64,
    /// The last sample before the crossing that its ramp may not raise: the end of the
    /// entry merge's stretch beside the road, or the body's last sample.
    pub grade_before: usize,
    /// The first sample after the crossing that its ramp may not raise: the body's
    /// first sample, or the start of the exit merge's stretch beside the road.
    pub grade_after: usize,
}

/// The length of a ramp that rises `rise_m`, metres, eased in and out so its steepest
/// grade is [`MAX_RAMP_GRADE`].
#[must_use]
pub fn ramp_length_m(rise_m: f64) -> f64 {
    rise_m.max(0.0) * RAMP_EASE_FACTOR / MAX_RAMP_GRADE
}

/// Where a sample lies across the main road.
#[derive(Debug, Clone, Copy)]
struct Across {
    /// Signed offset of the lane's centre from the road's centre line, metres, positive left.
    offset: f64,
    /// Half the road's width there, metres.
    road_half: f64,
    /// Whether the lane's footprint, plus the margin, overlaps the road.
    covers: bool,
}

/// Where each of `samples` lies across `track`.
fn across_track(samples: &[PitSample], track: &Layout) -> Vec<Across> {
    samples
        .iter()
        .map(|p| {
            let (s, offset) = track.position_of(p.pose.x, p.pose.y, None);
            let road_half = track.track_at(s).half_width;
            Across {
                offset,
                road_half,
                covers: offset.abs() - p.half_width < road_half + CROSSING_MARGIN_M,
            }
        })
        .collect()
}

/// The samples a crossing in `end`'s blend may not raise: the last one before it
/// and the first one after it. On the merge's side that is the end of the stretch
/// running on or beside the road from the merge (its taper, and the blend until it
/// draws clear); on the body's side it is the body's own end, so ramps never climb
/// over the pit area or its boxes.
fn limits(across: &[Across], samples: &[PitSample], end: PitEnd) -> (usize, usize) {
    // The body's first and last samples, and whether a sample may be in the merge's run.
    let last = samples.len().saturating_sub(1);
    let first_body = samples.iter().position(|p| p.part == PitPart::Body);
    let last_body = samples.iter().rposition(|p| p.part == PitPart::Body);
    let in_run = |i: usize| samples[i].part != PitPart::Body && across[i].covers;
    match end {
        PitEnd::Entry => {
            // From the entry merge forward while the lane is still on or beside the road.
            let mut run_end = 0;
            while run_end < last && in_run(run_end + 1) {
                run_end += 1;
            }
            (run_end, first_body.unwrap_or(last))
        }
        PitEnd::Exit => {
            // From the exit merge back while the lane is still on or beside the road.
            let mut run_start = last;
            while run_start > 0 && in_run(run_start - 1) {
                run_start -= 1;
            }
            (last_body.unwrap_or(0), run_start)
        }
    }
}

/// Whether the lane's centre passes over the road's centre line between `a` and `b`
/// (a jump to another stretch of track, far from either centre line, does not count).
fn passes_centre(a: &Across, b: &Across) -> bool {
    let near = a.offset.abs().min(b.offset.abs()) < a.road_half.max(b.road_half);
    a.offset.signum() != b.offset.signum() && near
}

/// The pass's end: the merge whose blend it is in.
fn end_of(part: PitPart) -> PitEnd {
    if part == PitPart::Entry {
        PitEnd::Entry
    } else {
        PitEnd::Exit
    }
}

/// The pit lane `samples`' crossings of `track`, with `spec`'s clearances. A crossing
/// inside a stretch held at grade (the lane never draws clear of the road first) is
/// still found, with no room for its ramps.
#[must_use]
pub fn find_crossings(samples: &[PitSample], track: &Layout, spec: &PitLaneSpec) -> Vec<Crossing> {
    // Step 1: each sample's place across the road.
    let across = across_track(samples, track);
    let mut crossings: Vec<Crossing> = Vec::new();
    // Step 2: every pass over the road's centre line in a blend.
    for k in 0..samples.len().saturating_sub(1) {
        let passes = passes_centre(&across[k], &across[k + 1]);
        let seen = crossings.last().is_some_and(|c| c.last > k);
        if !passes || seen || samples[k].part == PitPart::Body {
            continue;
        }
        // Step 3: the stretch round it whose footprint overlaps the road, within its limits.
        let end = end_of(samples[k].part);
        let (grade_before, grade_after) = limits(&across, samples, end);
        let (mut first, mut last) = (k, k + 1);
        while first > grade_before + 1 && across[first - 1].covers {
            first -= 1;
        }
        while last + 1 < grade_after && across[last + 1].covers {
            last += 1;
        }
        crossings.push(Crossing {
            end,
            first,
            last,
            clearance_m: spec.merge(end).clearance_m,
            grade_before,
            grade_after,
        });
    }
    crossings
}

impl Crossing {
    /// Whether the crossing lies clear of the stretches held at grade, so it can be raised.
    #[must_use]
    pub fn clear_of_ends(&self) -> bool {
        self.grade_before < self.first && self.last < self.grade_after
    }
}

/// The room each ramp of `c` has on level ground, metres: the shorter of the stretches
/// before and after it, or none when the crossing runs into a stretch held at grade.
fn ramp_room_m(samples: &[PitSample], c: &Crossing) -> f64 {
    if !c.clear_of_ends() {
        return 0.0;
    }
    let before = samples[c.first].s - samples[c.grade_before].s;
    let after = samples[c.grade_after].s - samples[c.last].s;
    before.min(after)
}

/// Warnings for each crossing: one when its ramps do not fit between it and its limits
/// (the merge's stretch beside the road and the pit body, measured on level ground),
/// and one when it meets the track at a very shallow angle. Both say where on the lap.
#[must_use]
pub fn crossing_warnings(
    samples: &[PitSample],
    crossings: &[Crossing],
    track: &Layout,
) -> Vec<PitWarning> {
    let mut warnings = Vec::new();
    for c in crossings {
        // Step 1: where the crossing is on the lap, and at what angle.
        let place = place_of(samples, c, track);
        // Step 2: whether the ramps fit the room there is.
        let room_m = ramp_room_m(samples, c);
        let needed_m = ramp_length_m(c.clearance_m);
        if room_m < needed_m {
            warnings.push(PitWarning::NoRoomToCross {
                end: c.end,
                room_m,
                needed_m,
                track_s: place.track_s,
                fitting_clearance_m: fitting_clearance_m(room_m),
            });
        }
        // Step 3: a shallow crossing is long and hard to fit, so say so (T-214).
        if place.angle_deg < MIN_CROSSING_ANGLE_DEG {
            warnings.push(PitWarning::ShallowCrossing {
                end: c.end,
                angle_deg: place.angle_deg,
                track_s: place.track_s,
                steer_leave_deg: None,
            });
        }
    }
    warnings
}

#[cfg(test)]
mod tests;
