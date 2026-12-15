//! Building a pit lane on the main track (T-039): place the body beside the track,
//! run each merge's taper along the track edge, join tapers and body with blends,
//! then sample the whole lane evenly and find its boxes, limiter and warnings.

use std::f64::consts::PI;

use super::place::{beside_track, station_of};
use super::shape::{PitBox, PitPart, PitSample, PitShape, PitShapeError};
use super::spec::{PitLaneSpec, Side};
use crate::layout::{Layout, PlanPoint, Pose, TrackSpec, build_layout, offset_point, smootherstep};

/// Spacing of a built pit lane's samples, metres (the export's centreline step).
pub const PIT_STEP_M: f64 = 1.0;
/// Blends tighter than this radius are flagged, metres.
pub const MIN_BLEND_RADIUS_M: f64 = 12.0;
/// How far from the lane's centre a parked car sits, as a share of the half width.
const BOX_OFFSET_SHARE: f64 = 0.5;
/// Slack when fitting boxes, metres: the sampled body can read a hair shorter than its elements.
const FIT_TOLERANCE_M: f64 = 0.05;
/// Points closer than this are merged when joining the parts, metres.
const JOIN_TOLERANCE_M: f64 = 1e-6;

/// An angle wrapped into -π to π.
#[must_use]
pub fn wrap_angle(a: f64) -> f64 {
    (a + PI).rem_euclid(2.0 * PI) - PI
}

/// One raw point of the joined lane, before even sampling.
#[derive(Debug, Clone, Copy)]
pub(super) struct Raw {
    /// Plan position.
    pub at: PlanPoint,
    /// Half the lane's width there, metres.
    pub half_width: f64,
    /// Which part it lies in.
    pub part: PitPart,
}

/// Points along the track edge from `from_s` to `to_s`, `beyond_m` outside the edge on `side`.
pub(super) fn taper(
    track: &Layout,
    from_s: f64,
    to_s: f64,
    side: Side,
    beyond_m: f64,
) -> Vec<PlanPoint> {
    let steps = ((to_s - from_s).abs() / PIT_STEP_M).ceil().max(1.0) as usize;
    (0..=steps)
        .map(|k| {
            let s = from_s + (to_s - from_s) * k as f64 / steps as f64;
            let pose = beside_track(track, s, side, beyond_m);
            (pose.x, pose.y)
        })
        .collect()
}

/// Appends `points` to `raw` as `part`, merging a first point that repeats the last.
/// A join point shared with the body belongs to the body, so the body's measured
/// length is exactly its own.
pub(super) fn push(raw: &mut Vec<Raw>, points: &[PlanPoint], half_width: f64, part: PitPart) {
    for &at in points {
        match raw.last_mut() {
            Some(last) if (last.at.0 - at.0).hypot(last.at.1 - at.1) <= JOIN_TOLERANCE_M => {
                if part == PitPart::Body {
                    (last.part, last.half_width) = (part, half_width);
                }
            }
            _ => raw.push(Raw {
                at,
                half_width,
                part,
            }),
        }
    }
}

/// Pushes a blend's `points`, its width easing smoothly by distance from `from_half`
/// (half width) at the first point to `to_half` at the last, so a merge narrower or
/// wider than the body widens or narrows without a kink.
pub(super) fn push_eased(
    raw: &mut Vec<Raw>,
    points: &[PlanPoint],
    (from_half, to_half): (f64, f64),
    part: PitPart,
) {
    let mut along = vec![0.0];
    for w in points.windows(2) {
        along.push(along[along.len() - 1] + (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1));
    }
    let total = along[along.len() - 1];
    for (at, s) in points.iter().zip(along) {
        let t = if total > 0.0 { s / total } else { 1.0 };
        let half = from_half + (to_half - from_half) * smootherstep(t);
        push(raw, &[*at], half, part);
    }
}

/// The body laid out from its anchor beside the track.
pub(super) fn build_body(
    spec: &PitLaneSpec,
    ids: &[String],
    track: &Layout,
) -> Result<Layout, PitShapeError> {
    let at = &spec.anchor.at;
    let s = station_of(at, ids, track)
        .ok_or_else(|| PitShapeError::UnknownElement(at.station.element.clone()))?;
    // The body's centre starts the gap plus its own half width outside the track edge.
    let half = spec.elements[0].spec.width_m() / 2.0;
    let mut start = beside_track(track, s, at.side, spec.anchor.gap_m + half);
    start.heading += spec.anchor.heading_deg.to_radians();
    let body = TrackSpec {
        elements: spec.elements.iter().map(|e| e.spec.clone()).collect(),
        start: Some(start),
        rotation_rad: None,
        closed: false,
    };
    build_layout(&body).map_err(PitShapeError::Body)
}

/// The running distance along `raw` at each of its points, metres.
pub(super) fn running(raw: &[Raw]) -> Vec<f64> {
    let mut along = vec![0.0];
    for w in raw.windows(2) {
        along.push(along[along.len() - 1] + (w[1].at.0 - w[0].at.0).hypot(w[1].at.1 - w[0].at.1));
    }
    along
}

/// Samples `raw` (two points or more) every [`PIT_STEP_M`] along its length, with headings from the path.
pub(super) fn resample(raw: &[Raw]) -> Vec<PitSample> {
    // Step 1: running distance at each raw point.
    let along = running(raw);
    let length = along[along.len() - 1];
    let steps = (length / PIT_STEP_M).ceil().max(1.0) as usize;
    // Step 2: walk the raw segments once, placing each even sample on its segment.
    let mut segment = 0;
    (0..=steps)
        .map(|k| {
            let s = length * k as f64 / steps as f64;
            while segment + 2 < raw.len() && along[segment + 1] < s {
                segment += 1;
            }
            let (a, b) = (raw[segment], raw[segment + 1]);
            let span = along[segment + 1] - along[segment];
            let t = if span > 0.0 {
                ((s - along[segment]) / span).clamp(0.0, 1.0)
            } else {
                0.0
            };
            PitSample {
                s,
                pose: Pose {
                    x: a.at.0 + (b.at.0 - a.at.0) * t,
                    y: a.at.1 + (b.at.1 - a.at.1) * t,
                    heading: (b.at.1 - a.at.1).atan2(b.at.0 - a.at.0),
                },
                half_width: a.half_width + (b.half_width - a.half_width) * t,
                part: if t < 1.0 { a.part } else { b.part },
            }
        })
        .collect()
}

/// The boxes that fit on the body, at most the number asked for.
pub(super) fn place_boxes(spec: &PitLaneSpec, shape: &PitShape) -> Vec<PitBox> {
    let body_m = shape.body_end_s - shape.body_start_s;
    let room = body_m + FIT_TOLERANCE_M - spec.boxes.first_m;
    let fit = if room < 0.0 {
        0
    } else {
        (room / spec.boxes.spacing_m).floor() as usize + 1
    };
    (0..fit.min(spec.boxes.count))
        .map(|i| {
            let s = shape.body_start_s + spec.boxes.first_m + i as f64 * spec.boxes.spacing_m;
            let at = shape.sample_at(s);
            let offset = spec.boxes.side.sign() * at.half_width * BOX_OFFSET_SHARE;
            let (x, y) = offset_point(&at.pose, offset);
            PitBox {
                s,
                pose: Pose {
                    x,
                    y,
                    heading: at.pose.heading,
                },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
