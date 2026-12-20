//! Building a pit lane on the main track (T-039): place the body beside the track,
//! run each merge's taper along the track edge, join tapers and body with blends,
//! then sample the whole lane evenly and find its boxes, limiter and warnings.

use std::f64::consts::PI;

use super::box_layout::{boxes_in_rows, column_of, column_share, row_of, rows_used};
use super::place::{beside_track, station_of};
use super::shape::{PitBox, PitPart, PitSample, PitShape, PitShapeError};
use super::spec::{Merge, PitLaneSpec, Side};
use crate::layout::{Layout, PlanPoint, Pose, TrackSpec, build_layout, offset_point, smootherstep};

/// Spacing of a built pit lane's samples, metres (the export's centreline step).
pub const PIT_STEP_M: f64 = 1.0;
/// Blends tighter than this radius are flagged, metres.
pub const MIN_BLEND_RADIUS_M: f64 = 12.0;
/// Slack when fitting boxes, metres: the sampled body can read a hair shorter than its elements.
const FIT_TOLERANCE_M: f64 = 0.05;
/// Half the width of a flared merge's tip, metres: the lane never closes to a
/// zero-width point, which would leave degenerate triangles in the road mesh.
pub const MOUTH_TIP_HALF_M: f64 = 0.1;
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

/// The half width of a flared lane `from_merge_m` along from its merge: the tip's
/// half width at the merge, easing smoothly to `half_m` once `flare_m` has gone.
/// Without a flare the lane is at full width at once.
pub(super) fn flared_half(from_merge_m: f64, flare_m: f64, half_m: f64) -> f64 {
    let tip = MOUTH_TIP_HALF_M.min(half_m);
    if flare_m <= 0.0 {
        return half_m;
    }
    tip + (half_m - tip) * smootherstep((from_merge_m / flare_m).clamp(0.0, 1.0))
}

/// Half the lane's width right at `merge`: the tip's when it flares, else the full width's.
#[must_use]
pub fn merge_tip_half_m(merge: &Merge) -> f64 {
    flared_half(0.0, merge.flare_m, merge.width_m / 2.0)
}

/// A merge's taper along the track edge, from the merge at `merge_s` out to `far_s`,
/// each point with its half width: the lane opens over `flare_m` (a longer flare goes on
/// along the blend, see `flare.rs`) from a point at the merge, with its near edge always on the track edge.
pub(super) fn flared_taper(
    track: &Layout,
    (merge_s, far_s): (f64, f64),
    side: Side,
    half_m: f64,
    flare_m: f64,
) -> Vec<(PlanPoint, f64)> {
    let steps = ((far_s - merge_s).abs() / PIT_STEP_M).ceil().max(1.0) as usize;
    (0..=steps)
        .map(|k| {
            let s = merge_s + (far_s - merge_s) * k as f64 / steps as f64;
            let half = flared_half((s - merge_s).abs(), flare_m, half_m);
            // The centre sits one half width out, so the near edge stays on the track edge.
            let pose = beside_track(track, s, side, half);
            ((pose.x, pose.y), half)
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

/// Appends `points` (each with its own half width) to `raw` as `part`, as [`push`] does.
pub(super) fn push_flared(raw: &mut Vec<Raw>, points: &[(PlanPoint, f64)], part: PitPart) {
    for &(at, half) in points {
        push(raw, &[at], half, part);
    }
}

/// Which stretch of a blend the width change happens on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum EaseOn {
    /// The last this-many metres of the blend (an entry's, next to the pit area).
    Last(f64),
    /// The first this-many metres of the blend (an exit's, next to the pit area).
    First(f64),
}

impl EaseOn {
    /// The `(start, end)` distances along a blend `total_m` long between which the width eases.
    /// A stretch longer than the blend covers all of it.
    fn window(self, total_m: f64) -> (f64, f64) {
        match self {
            Self::Last(m) => ((total_m - m).max(0.0), total_m),
            Self::First(m) => (0.0, m.min(total_m)),
        }
    }
}

/// Pushes a blend's `points`. The width holds at `from_half` and eases smoothly to
/// `to_half` over the `ease` stretch only, so a road narrower or wider than the pit
/// area keeps its width until it nears the area, then widens or narrows without a kink.
pub(super) fn push_eased(
    raw: &mut Vec<Raw>,
    points: &[PlanPoint],
    (from_half, to_half): (f64, f64),
    (ease, part): (EaseOn, PitPart),
) {
    let mut along = vec![0.0];
    for w in points.windows(2) {
        along.push(along[along.len() - 1] + (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1));
    }
    let total = along[along.len() - 1];
    let (start, end) = ease.window(total);
    for (at, s) in points.iter().zip(along) {
        // A zero-length stretch is a step at its position.
        let t = if end > start {
            ((s - start) / (end - start)).clamp(0.0, 1.0)
        } else {
            f64::from(u8::from(s >= end))
        };
        let half = from_half + (to_half - from_half) * smootherstep(t);
        push(raw, &[*at], half, part);
    }
}

/// `points` (a blend) with the road's offset in the pit area settled out over the
/// width-easing stretch `ease`: the blend meets the pit area `offset_m` to the left of
/// its centre, and across the stretch the road slides back to the centre as it widens
/// (an entry) or out from it as it narrows (an exit). With the offset that lines the
/// road's edge up with the area's, that edge stays put while the other side moves.
pub(super) fn settled_into_area(
    points: &[PlanPoint],
    offset_m: f64,
    ease: EaseOn,
) -> Vec<PlanPoint> {
    if offset_m == 0.0 || points.len() < 2 {
        return points.to_vec();
    }
    // Step 1: running distance along the blend, and the stretch the road slides over.
    let mut along = vec![0.0];
    for w in points.windows(2) {
        along.push(along[along.len() - 1] + (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1));
    }
    let (start, end) = ease.window(along[along.len() - 1]);
    let last = points.len() - 1;
    points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            // Step 2: how far through the stretch this point is; a zero-length stretch is a step.
            let t = if end > start {
                ((along[i] - start) / (end - start)).clamp(0.0, 1.0)
            } else {
                f64::from(u8::from(along[i] >= end))
            };
            let eased = smootherstep(t);
            // An entry has slid back to the centre at its end; an exit starts at the centre.
            let shift = match ease {
                EaseOn::Last(_) => -offset_m * eased,
                EaseOn::First(_) => -offset_m * (1.0 - eased),
            };
            // Step 3: slide along the left normal of the blend's local direction.
            let (before, after) = (points[i.saturating_sub(1)], points[(i + 1).min(last)]);
            let heading = (after.1 - before.1).atan2(after.0 - before.0);
            offset_point(
                &Pose {
                    x: p.0,
                    y: p.1,
                    heading,
                },
                shift,
            )
        })
        .collect()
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

/// The boxes that fit on the body, at most the number asked for. Box `i` sits in the row
/// and column [`box_layout`](super::box_layout) gives it; a row is `spacing_m` (front to
/// front) after the one before. P1 is the row nearest the pit exit, so the numbers run
/// from the far end of the body back towards its start.
pub(super) fn place_boxes(spec: &PitLaneSpec, shape: &PitShape) -> Vec<PitBox> {
    let body_m = shape.body_end_s - shape.body_start_s;
    let room = body_m + FIT_TOLERANCE_M - spec.boxes.first_m;
    // How many rows the body holds, then how many boxes those rows hold.
    let rows_fit = if room < 0.0 {
        0
    } else {
        (room / spec.boxes.spacing_m).floor() as usize + 1
    };
    let columns = spec.boxes.effective_columns();
    let fit = boxes_in_rows(rows_fit, columns).min(spec.boxes.count);
    let rows = rows_used(fit, columns);
    (0..fit)
        .map(|i| {
            // Row 0 is the last one along the body, the one nearest the exit.
            let row_from_start = rows - 1 - row_of(i, columns);
            let s = shape.body_start_s
                + spec.boxes.first_m
                + row_from_start as f64 * spec.boxes.spacing_m;
            let at = shape.sample_at(s);
            // The column's share of the half width, towards the garage side.
            let column_at = column_share(column_of(i, columns));
            let offset = spec.boxes.side.sign() * at.half_width * column_at;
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
mod column_tests;
#[cfg(test)]
mod tests;
