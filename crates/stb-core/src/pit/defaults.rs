//! A new pit lane with sensible defaults, laid beside one main-track element.

use super::box_layout::DEFAULT_COLUMNS;
use super::bridge::Bridge;
use super::markings::PitMarkings;
use super::spec::{
    BodyAnchor, Limiter, Merge, PitBoxes, PitElement, PitLaneSpec, Side, TrackPoint,
};
use crate::layout::{CornerSpec, ElementSpec, Station, StraightSpec, TrackSpec, TurnDirection};
use crate::scene::DEFAULT_PIT_BOXES;
use crate::surface::ProfilePreset;

/// Width of a new pit lane body, metres.
pub const DEFAULT_PIT_WIDTH_M: f64 = 10.0;
/// Gap between the main track's edge and a new body's near edge, metres.
pub const DEFAULT_GAP_M: f64 = 12.0;
/// Taper length of a new merge, metres.
pub const DEFAULT_TAPER_M: f64 = 20.0;
/// Flare length of a new merge, metres: the lane opens from a point on the track edge.
pub const DEFAULT_FLARE_M: f64 = 15.0;
/// Length over which a new merge's road narrows or widens into the pit area, metres.
pub const DEFAULT_AREA_TAPER_M: f64 = 20.0;
/// Angle at which a new merge's road leaves or joins the track edge, degrees: it runs
/// along the edge, then curves away.
pub const DEFAULT_LEAVE_DEG: f64 = 0.0;
/// Where a new merge's road meets the pit area across its width, metres from the
/// area's centre: in the middle.
pub const DEFAULT_AREA_OFFSET_M: f64 = 0.0;
/// Height of a new merge's road over the main road where it crosses the track, metres
/// (T-086): a metre above the 4.5 m under which the validator flags a pit lane too
/// close to a road over or under it.
pub const DEFAULT_CROSSING_CLEARANCE_M: f64 = 5.5;
/// A new pit speed limit, km/h.
pub const DEFAULT_SPEED_KMH: f64 = 60.0;
/// A new limiter starts this far before the body (negative: in the entry blend), metres.
pub const DEFAULT_LIMITER_START_M: f64 = -10.0;
/// A new limiter ends this far after the body (positive: in the exit blend), metres.
pub const DEFAULT_LIMITER_END_M: f64 = 10.0;
/// Distance from the body's start to the first box, metres.
pub const DEFAULT_FIRST_BOX_M: f64 = 20.0;
/// Distance between boxes, metres.
pub const DEFAULT_BOX_SPACING_M: f64 = 10.0;
/// Where a new body starts along its main-track element (0 to 1).
const BODY_START_FRACTION: f64 = 0.25;
/// Share of the main-track element's length a new body runs beside.
const BODY_SHARE: f64 = 0.5;
/// The entry merge of a new pit lane, as a fraction along the element.
const ENTRY_FRACTION: f64 = 0.0;
/// The exit merge of a new pit lane, as a fraction along the element.
const EXIT_FRACTION: f64 = 1.0;
/// Prefix of pit body element ids (`p1`, `p2`, ...).
pub const PIT_ELEMENT_ID_PREFIX: &str = "p";
/// Id of a new body's first element.
pub const FIRST_PIT_ELEMENT_ID: &str = "p1";

/// The inside of a circuit: left when its corners turn left overall, else right.
#[must_use]
pub fn inside_side(track: &TrackSpec) -> Side {
    let net_deg: f64 = track
        .elements
        .iter()
        .map(|e| match e {
            ElementSpec::Corner(CornerSpec {
                direction,
                turn_deg,
                ..
            }) => match direction {
                TurnDirection::Left => *turn_deg,
                TurnDirection::Right => -turn_deg,
            },
            ElementSpec::Straight(_) => 0.0,
        })
        .sum();
    if net_deg >= 0.0 {
        Side::Left
    } else {
        Side::Right
    }
}

impl PitLaneSpec {
    /// A new pit lane on `side` of the main element `element_id`, which is
    /// `element_length_m` long: one straight body beside its middle, entering at
    /// the element's start and rejoining at its end, with garages away from the track.
    #[must_use]
    pub fn beside(element_id: &str, element_length_m: f64, side: Side) -> Self {
        let point = |fraction| TrackPoint {
            station: Station::new(element_id, fraction),
            side,
        };
        let merge = |fraction| Merge {
            at: point(fraction),
            taper_m: DEFAULT_TAPER_M,
            flare_m: DEFAULT_FLARE_M,
            width_m: DEFAULT_PIT_WIDTH_M,
            area_taper_m: DEFAULT_AREA_TAPER_M,
            leave_deg: DEFAULT_LEAVE_DEG,
            area_offset_m: DEFAULT_AREA_OFFSET_M,
            clearance_m: DEFAULT_CROSSING_CLEARANCE_M,
            bridge: Bridge::default(),
            points: Vec::new(),
        };
        let body = ElementSpec::Straight(StraightSpec {
            width_m: DEFAULT_PIT_WIDTH_M,
            length_m: Some(element_length_m * BODY_SHARE),
        });
        Self {
            anchor: BodyAnchor {
                at: point(BODY_START_FRACTION),
                gap_m: DEFAULT_GAP_M,
                heading_deg: 0.0,
            },
            elements: vec![PitElement {
                id: FIRST_PIT_ELEMENT_ID.to_owned(),
                spec: body,
            }],
            entry: merge(ENTRY_FRACTION),
            exit: merge(EXIT_FRACTION),
            boxes: PitBoxes {
                count: DEFAULT_PIT_BOXES,
                first_m: DEFAULT_FIRST_BOX_M,
                spacing_m: DEFAULT_BOX_SPACING_M,
                side,
                columns: DEFAULT_COLUMNS,
            },
            limiter: Limiter {
                speed_kmh: DEFAULT_SPEED_KMH,
                start_m: DEFAULT_LIMITER_START_M,
                end_m: DEFAULT_LIMITER_END_M,
            },
            profile: ProfilePreset::Flat,
            markings: PitMarkings::standard(),
        }
    }
}

#[cfg(test)]
mod tests;
