//! Reversing a pit lane with its track (slice I, B-06): the same pit lane, driven the
//! other way. Nothing moves on the ground; every description of it is turned round:
//!
//! - The entry and the exit swap. Each merge keeps its place on the road (its fraction
//!   along the element counts from the other end), takes the other side, and its blend
//!   points are read from the other end with their sideways pushes mirrored.
//! - The body's elements run in the opposite order, each mirrored, from where the body
//!   used to end: the anchor is that end's place beside the track.
//! - The boxes are counted from the other end of the body and take the other side; the
//!   speed limit zone swaps its two ends; a camber falls to the other side.
//!
//! Reversing twice gives back the lane it started from (up to the anchor's rounding).

use std::fmt;

use super::build::{build_body, wrap_angle};
use super::check::PitError;
use super::shape::{PitShape, PitShapeError};
use super::spec::{
    BlendPoint, BodyAnchor, Limiter, Merge, PitBoxes, PitElement, PitLaneSpec, Side,
};
use super::{assemble::build_pit, spec::TrackPoint};
use crate::editor::reversed_element;
use crate::layout::{Layout, Station, station_at};

/// Reversed distances and angles are rounded to this step (a micrometre, or its angle), so
/// turning a lane round twice gives back the numbers it started with, not their noise.
const ROUND_STEP: f64 = 1e-6;

/// `value` rounded to [`ROUND_STEP`].
fn rounded(value: f64) -> f64 {
    (value / ROUND_STEP).round() * ROUND_STEP
}

/// Why a pit lane could not be reversed.
#[derive(Debug, Clone, PartialEq)]
pub enum PitReverseError {
    /// The lane does not build on the track as it is, so there is nothing to mirror.
    Shape(PitShapeError),
    /// The body's far end is not at a place the track's elements can name.
    NoStation,
    /// The reversed lane would break one of the pit lane's limits.
    Limit(PitError),
}

impl fmt::Display for PitReverseError {
    /// A one-line description for the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shape(e) => write!(f, "{e}"),
            Self::NoStation => write!(f, "the pit lane's far end is not beside the track"),
            Self::Limit(e) => write!(f, "the reversed pit lane {e}; move its body, then reverse"),
        }
    }
}

impl std::error::Error for PitReverseError {}

/// A track point seen driving the other way: the same place on the element, counted
/// from its other end, on the other side.
fn reversed_point(point: &TrackPoint) -> TrackPoint {
    TrackPoint {
        station: Station::new(
            &point.station.element,
            rounded(1.0 - point.station.fraction),
        ),
        side: point.side.opposite(),
    }
}

/// A merge seen driving the other way: its blend is read from its other end.
fn reversed_merge(merge: &Merge) -> Merge {
    Merge {
        at: reversed_point(&merge.at),
        area_offset_m: -merge.area_offset_m,
        points: merge
            .points
            .iter()
            .map(|p| BlendPoint {
                along: rounded(1.0 - p.along),
                offset_m: -p.offset_m,
                ..p.clone()
            })
            .collect(),
        ..merge.clone()
    }
}

/// The speed limit zone seen driving the other way: its two ends swap.
fn reversed_limiter(limiter: &Limiter) -> Limiter {
    Limiter {
        speed_kmh: limiter.speed_kmh,
        start_m: -limiter.end_m,
        end_m: -limiter.start_m,
    }
}

/// The boxes counted from the body's other end, on the other side. Only the boxes that
/// fit are kept, so the reversed lane has the same ones in the same places.
fn reversed_boxes(boxes: &PitBoxes, shape: &PitShape) -> PitBoxes {
    let side = boxes.side.opposite();
    // P1 is the box nearest the old exit, so its row is the body's far end.
    let Some(last) = shape.boxes.first() else {
        return PitBoxes {
            side,
            ..boxes.clone()
        };
    };
    let body_m = shape.body_end_s - shape.body_start_s;
    PitBoxes {
        count: shape.boxes.len(),
        first_m: rounded((body_m - (last.s - shape.body_start_s)).max(0.0)),
        side,
        ..boxes.clone()
    }
}

/// Where the body starts when driven the other way: beside the track at the old
/// body's end, turned round. `elements` are the reversed body elements.
fn reversed_anchor(
    spec: &PitLaneSpec,
    elements: &[PitElement],
    ids: &[String],
    track: &Layout,
) -> Result<BodyAnchor, PitReverseError> {
    // Step 1: the old body's end, and where the track passes it.
    let body = build_body(spec, ids, track).map_err(PitReverseError::Shape)?;
    let end = body.samples[body.samples.len() - 1].pose;
    let (s, lateral) = track.position_of(end.x, end.y, None);
    let (here, station) = (track.track_at(s), station_at(s, ids, track));
    let station = station.ok_or(PitReverseError::NoStation)?;
    // Step 2: the gap is what is left of the offset after the track's and the body's half widths.
    let first_half = elements[0].spec.width_m() / 2.0;
    let side = if lateral >= 0.0 {
        Side::Left
    } else {
        Side::Right
    };
    // Step 3: both headings turn half a lap, so the angle between them is unchanged.
    let turn = wrap_angle(end.heading - here.pose.heading);
    Ok(BodyAnchor {
        at: reversed_point(&TrackPoint { station, side }),
        gap_m: rounded((lateral.abs() - here.half_width - first_half).max(0.0)),
        heading_deg: rounded(turn.to_degrees()),
    })
}

/// `spec`, which sits on `track` (built from the element ids `ids`), as it reads once
/// the track is driven the other way. The result belongs on the reversed track, whose
/// elements keep their ids.
///
/// # Errors
/// [`PitReverseError`] when the lane does not build on `track`, or its far end is so
/// far from the track, or turned so far, that the reversed anchor would be out of range.
pub fn reversed_pit(
    spec: &PitLaneSpec,
    ids: &[String],
    track: &Layout,
) -> Result<PitLaneSpec, PitReverseError> {
    // Step 1: the body's elements in the other order, each mirrored.
    let elements: Vec<PitElement> = spec
        .elements
        .iter()
        .rev()
        .map(|e| PitElement {
            id: e.id.clone(),
            spec: reversed_element(&e.spec),
        })
        .collect();
    // Step 2: the anchor, the boxes and the parts that swap ends.
    let shape = build_pit(spec, ids, track).map_err(PitReverseError::Shape)?;
    let reversed = PitLaneSpec {
        anchor: reversed_anchor(spec, &elements, ids, track)?,
        entry: reversed_merge(&spec.exit),
        exit: reversed_merge(&spec.entry),
        boxes: reversed_boxes(&spec.boxes, &shape),
        limiter: reversed_limiter(&spec.limiter),
        profile: spec.profile.mirrored(),
        elements,
        ..spec.clone()
    };
    // Step 3: the result must pass the same checks as any edit.
    let reversed_ids: Vec<String> = ids.iter().rev().cloned().collect();
    reversed
        .check(&reversed_ids)
        .map_err(PitReverseError::Limit)?;
    Ok(reversed)
}

#[cfg(test)]
mod tests;
