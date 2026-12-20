//! The serializable description of a pit lane (T-039, concept A): a body built
//! from ordinary elements, plus an entry and an exit that blend it into the main
//! track. Field names are camelCase, as in the rest of a `.stbtrack` save.
//!
//! Every place on the main track is held as an element id plus a fraction along
//! that element, the same way the start/finish line is anchored, so editing
//! another element never moves a merge point or the body.

use serde::{Deserialize, Serialize};

use super::bridge::Bridge;
use super::defaults::{
    DEFAULT_AREA_TAPER_M, DEFAULT_CROSSING_CLEARANCE_M, DEFAULT_FLARE_M, DEFAULT_PIT_WIDTH_M,
};
use super::markings::PitMarkings;
use crate::layout::{ElementSpec, Station};
use crate::surface::ProfilePreset;

/// A side of a lane, looking in the driving direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    /// The driver's left.
    Left,
    /// The driver's right.
    Right,
}

impl Side {
    /// The other side.
    #[must_use]
    pub fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    /// `1.0` for left and `-1.0` for right: the sign of a leftward lateral offset.
    #[must_use]
    pub fn sign(self) -> f64 {
        match self {
            Self::Left => 1.0,
            Self::Right => -1.0,
        }
    }
}

/// A place at one edge of the main track: a shared [`Station`] plus the edge.
/// Saved flat, as `{"element", "fraction", "side"}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackPoint {
    /// The main-track element it sits on and how far along it.
    #[serde(flatten)]
    pub station: Station,
    /// Which edge of the main track.
    pub side: Side,
}

/// A user control point on a blend, like an added racing line point (LINE-3).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlendPoint {
    /// Unique within its blend (`n1`, `n2`, ...).
    pub id: String,
    /// How far along the blend, strictly between 0 (the merge) and 1 (the body).
    pub along: f64,
    /// Sideways shift from the blend's default curve, metres, positive left.
    pub offset_m: f64,
}

/// The merge width a file without one gets: the default pit lane width.
const fn default_merge_width_m() -> f64 {
    DEFAULT_PIT_WIDTH_M
}

/// The flare a file without one gets: the default flare, so older pit lanes open
/// smoothly from the track edge too.
const fn default_flare_m() -> f64 {
    DEFAULT_FLARE_M
}

/// The area taper a file without one gets: the default, so older pit lanes keep a
/// static-width road and ease into the pit area only over this distance.
const fn default_area_taper_m() -> f64 {
    DEFAULT_AREA_TAPER_M
}

/// The crossing clearance a file without one gets: the default (T-086).
const fn default_clearance_m() -> f64 {
    DEFAULT_CROSSING_CLEARANCE_M
}

/// One end of the pit lane where it leaves or rejoins the main track, with the
/// "merge attributes" the user edits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Merge {
    /// Where the pit lane meets the main track's edge. Dragging it along the track
    /// moves the merge closer to or further from the body; either side is allowed.
    pub at: TrackPoint,
    /// Distance the lane runs alongside the track edge before it turns away, metres.
    pub taper_m: f64,
    /// Length over which the lane opens from a point on the track edge to its full
    /// width, metres, at the merge end of the taper. Zero starts the lane square,
    /// at full width. Never longer than the taper (the build clamps it), so the lane
    /// has its full width where the blend starts.
    #[serde(default = "default_flare_m")]
    pub flare_m: f64,
    /// Width of the entry or exit road, metres. It stays this wide from the flare to
    /// the pit area's taper, then eases to the body's width. Files saved before it
    /// existed get the default pit lane width.
    #[serde(default = "default_merge_width_m")]
    pub width_m: f64,
    /// Length of the stretch next to the pit area over which the road eases from
    /// its own width to the pit area's, metres. Longer than the blend, it covers
    /// the whole blend.
    #[serde(default = "default_area_taper_m")]
    pub area_taper_m: f64,
    /// How sharply the road turns off the track edge at the end of the taper, degrees:
    /// zero leaves along the edge and curves away smoothly; more cuts away at an
    /// angle (an entry turns toward the pit, an exit arrives turning toward the track).
    #[serde(default)]
    pub leave_deg: f64,
    /// Where the road meets the pit area across its width, metres from the area's
    /// centre, positive to the left of the driving direction. Zero joins in the
    /// middle; a narrow road offset by half the difference of the two half widths lines
    /// up with one edge of the pit area, and the road then widens on its other side only.
    #[serde(default)]
    pub area_offset_m: f64,
    /// Where the road crosses the track on its way to the pit area (T-086), how far its
    /// surface stands over the main road's, metres. Its road climbs to that height on
    /// ramps off the track either side. Unused when the road never crosses the track.
    #[serde(default = "default_clearance_m")]
    pub clearance_m: f64,
    /// What the road's bridge is built like where it crosses the track (T-220): deck
    /// slab, parapets, abutments and piers. Unused when the road never crosses it.
    #[serde(default)]
    pub bridge: Bridge,
    /// Control points that reshape the blend between the merge and the body.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<BlendPoint>,
}

/// Where the pit lane body starts, relative to the main track.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BodyAnchor {
    /// The main-track point the body starts beside.
    pub at: TrackPoint,
    /// Gap between the main track's edge and the body's near edge, metres.
    pub gap_m: f64,
    /// Turn of the body's first element from the track's heading there, degrees, positive left.
    #[serde(default)]
    pub heading_deg: f64,
}

/// One element of the pit lane body: any main-track element kind, with an id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PitElement {
    /// Unique within the body (`p1`, `p2`, ...).
    pub id: String,
    /// The element itself, saved exactly like a main-track element.
    #[serde(flatten)]
    pub spec: ElementSpec,
}

/// The pit boxes (`AC_PIT_n` at export) laid along the body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PitBoxes {
    /// Number of boxes; also `pitboxes` in `ui_track.json`.
    pub count: usize,
    /// Distance from the body's start to the first box, metres.
    pub first_m: f64,
    /// Distance between neighbouring boxes, metres.
    pub spacing_m: f64,
    /// Which side of the pit lane the garages are on. With two or more columns it is the
    /// side of the P1 column (the first column, see [`box_layout`](super::box_layout)).
    pub side: Side,
    /// Columns of boxes across the lane (T-281); 1 is a single line. Boxes are numbered
    /// from the pit exit, one row at a time, P1 in the column on `side`.
    #[serde(default = "one_column", skip_serializing_if = "is_one_column")]
    pub columns: usize,
}

/// A saved lane with no `columns` holds one line of boxes.
fn one_column() -> usize {
    super::box_layout::DEFAULT_COLUMNS
}

/// True for a single line of boxes, which a save leaves out so old files stay identical.
#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if passes a reference"
)]
fn is_one_column(columns: &usize) -> bool {
    *columns == super::box_layout::DEFAULT_COLUMNS
}

impl PitBoxes {
    /// The columns actually laid out: `columns` kept from one to the most a lane holds now.
    #[must_use]
    pub fn effective_columns(&self) -> usize {
        self.columns.clamp(1, super::box_layout::ACTIVE_COLUMNS)
    }
}

/// The speed-limited part of the pit lane.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Limiter {
    /// The limit, km/h.
    pub speed_kmh: f64,
    /// Where the limit starts, metres from the body's start; negative is back in the entry blend.
    pub start_m: f64,
    /// Where it ends, metres from the body's end; positive is on into the exit blend.
    pub end_m: f64,
}

/// A whole pit lane.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PitLaneSpec {
    /// Where the body starts.
    pub anchor: BodyAnchor,
    /// The body's elements in driving order.
    pub elements: Vec<PitElement>,
    /// Where cars leave the main track.
    pub entry: Merge,
    /// Where cars rejoin it.
    pub exit: Merge,
    /// The pit boxes.
    pub boxes: PitBoxes,
    /// The speed limit zone.
    pub limiter: Limiter,
    /// The cross-section of the whole lane (flat, crowned or cambered), the same
    /// presets as the road profile's. Files saved before it existed are flat.
    #[serde(default)]
    pub profile: ProfilePreset,
    /// The painted lines and pit box outlines. Files saved before they existed paint nothing.
    #[serde(default)]
    pub markings: PitMarkings,
}

/// Which end of the pit lane a merge is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PitEnd {
    /// The pit entry.
    Entry,
    /// The pit exit.
    Exit,
}

impl PitLaneSpec {
    /// The merge at `end`.
    #[must_use]
    pub fn merge(&self, end: PitEnd) -> &Merge {
        match end {
            PitEnd::Entry => &self.entry,
            PitEnd::Exit => &self.exit,
        }
    }

    /// The merge at `end`, to change.
    pub fn merge_mut(&mut self, end: PitEnd) -> &mut Merge {
        match end {
            PitEnd::Entry => &mut self.entry,
            PitEnd::Exit => &mut self.exit,
        }
    }

    /// True when a merge joins the track on the other side from the body, so the
    /// blend has to cross the track, on a bridge over it (T-086).
    #[must_use]
    pub fn crosses_track(&self, end: PitEnd) -> bool {
        self.merge(end).at.side != self.anchor.at.side
    }
}

#[cfg(test)]
mod tests;
