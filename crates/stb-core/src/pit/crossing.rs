//! Where a pit lane crosses the track (T-086): the stretches of its samples that lie
//! over the main road, found in plan where the lane's centre passes from one side of
//! the track to the other, and whether each has room to climb over it.
//!
//! The lane's ends always meet the track at grade, so the samples that run beside or
//! on the road from either end (the merge's taper and the blend until it draws clear)
//! stay on the ground. A crossing's ramps must fit between those and the crossing.

use super::shape::{PitPart, PitSample, PitWarning};
use super::spec::{PitEnd, PitLaneSpec};
use crate::layout::Layout;
use crate::terrain::SPAN_SHOULDER_M;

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
    /// The last sample before the crossing that must stay at grade (the entry end's).
    pub grade_before: usize,
    /// The first sample after the crossing that must stay at grade (the exit end's).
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

/// The samples at each end that run on or beside the road from the merge: the last
/// such sample from the entry, and the first from the exit.
fn at_grade(across: &[Across]) -> (usize, usize) {
    let n = across.len();
    let entry = across
        .iter()
        .position(|a| !a.covers)
        .unwrap_or(n)
        .saturating_sub(1);
    let exit = across.iter().rposition(|a| !a.covers).map_or(0, |i| i + 1);
    (entry, exit.min(n - 1))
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
    // Step 1: each sample's place across the road, and the runs held at grade at the ends.
    let across = across_track(samples, track);
    let (grade_before, grade_after) = at_grade(&across);
    let mut crossings: Vec<Crossing> = Vec::new();
    // Step 2: every pass over the road's centre line in a blend.
    for k in 0..samples.len() - 1 {
        let passes = passes_centre(&across[k], &across[k + 1]);
        let seen = crossings.last().is_some_and(|c| c.last > k);
        if !passes || seen || samples[k].part == PitPart::Body {
            continue;
        }
        // Step 3: the stretch round it whose footprint overlaps the road, between the end runs.
        let (mut first, mut last) = (k, k + 1);
        while first > grade_before + 1 && across[first - 1].covers {
            first -= 1;
        }
        while last + 1 < grade_after && across[last + 1].covers {
            last += 1;
        }
        let end = end_of(samples[k].part);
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

/// A warning for each crossing whose ramps do not fit between it and the stretches
/// held at grade at the lane's ends, measured on level ground.
#[must_use]
pub fn crossing_warnings(samples: &[PitSample], crossings: &[Crossing]) -> Vec<PitWarning> {
    crossings
        .iter()
        .filter_map(|c| {
            // No room at all when the crossing runs into a stretch held at grade.
            let before = samples[c.first].s - samples[c.grade_before].s;
            let after = samples[c.grade_after].s - samples[c.last].s;
            let room_m = if c.clear_of_ends() {
                before.min(after)
            } else {
                0.0
            };
            let needed_m = ramp_length_m(c.clearance_m);
            (room_m < needed_m).then_some(PitWarning::NoRoomToCross {
                end: c.end,
                room_m,
                needed_m,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
