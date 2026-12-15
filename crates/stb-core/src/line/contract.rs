//! The racing line's public types and the [`LineGenerator`] interface (LINE-1 to LINE-5).
//! A port of the web app's `core/line/contract.ts`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::layout::Layout;

/// What a handle marks on a corner (LINE-3, LINE-4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HandleKind {
    /// Where the line starts turning in, on the corner's outside.
    Entry,
    /// Where the line touches the corner's inside.
    Apex,
    /// Where the line is back on the outside after the corner.
    Exit,
    /// A point the user added before points had a kind.
    Point,
}

impl HandleKind {
    /// The kind's name as saves and handle ids spell it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Entry => "entry",
            Self::Apex => "apex",
            Self::Exit => "exit",
            Self::Point => "point",
        }
    }
}

/// Where the user has moved one of the line's own handles (LINE-3).
///
/// Stored relative to the handle's default place along the track, so the edit
/// survives track changes before the corner. Field names match the web app's saves.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HandleEdit {
    /// Distance moved along the track from the handle's default place, metres. Positive is later.
    pub along_m: f64,
    /// Offset from the centreline, metres. Positive is left. Clamped to the usable width.
    pub offset_m: f64,
    /// True when the user removed this default point, until reset or undo.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub removed: bool,
}

/// A placement point the user added by tapping the line (LINE-3).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddedPoint {
    /// Stable id, unique within the line, for example `"u3"`.
    pub id: String,
    /// Centreline distance, metres.
    pub track_s: f64,
    /// Offset from the centreline, metres; positive is left. Clamped to the usable width.
    pub offset_m: f64,
    /// What it was added as; `None` for points added before the chooser, shown as plain points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<HandleKind>,
}

/// The user's edits by handle id. Ordered, so saves are stable.
pub type HandleEdits = BTreeMap<String, HandleEdit>;

/// Input to a line generator.
#[derive(Debug, Clone, Copy)]
pub struct LineInput<'a> {
    /// The track to drive.
    pub layout: &'a Layout,
    /// Closest the line's centre may come to a track edge, metres: half the car width plus a gap.
    pub edge_margin_m: f64,
    /// Moves and removals of the line's own handles. Empty gives the default line exactly (LINE-5).
    pub edits: &'a HandleEdits,
    /// Points the user added (LINE-3). The line passes through each one.
    pub added: &'a [AddedPoint],
}

/// One sample along the racing line, in the plan view (x east, y north).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinePoint {
    /// East, metres.
    pub x: f64,
    /// North, metres.
    pub y: f64,
    /// Distance along the line itself from its start, metres.
    pub s: f64,
    /// Centreline distance of the matching track point, metres.
    pub track_s: f64,
    /// Signed offset from the centreline, metres. Positive is left of the direction of travel.
    pub offset_m: f64,
    /// Direction of travel, radians, kept continuous along the line.
    pub heading: f64,
    /// Signed curvature, 1/m. Positive turns left.
    pub curvature: f64,
}

/// A draggable point that shapes the line, placed by centreline distance and offset.
#[derive(Debug, Clone, PartialEq)]
pub struct LineHandle {
    /// Stable id, unique within the line, for example `"c0-apex-1"`.
    pub id: String,
    /// What the handle marks.
    pub kind: HandleKind,
    /// Index of the corner it belongs to; `None` for an added point.
    pub corner_index: Option<usize>,
    /// Index of its corner complex (corners joined by a short straight); `None` for an added point.
    pub complex_index: Option<usize>,
    /// Centreline distance, metres. The first entry and last exit may lie past the track's ends.
    pub track_s: f64,
    /// Signed offset from the centreline, metres. Positive is left.
    pub offset_m: f64,
    /// Where the default line puts this handle, metres. Edits are measured from here.
    pub default_track_s: f64,
    /// Earliest the handle may sit along the track, metres.
    pub min_track_s: f64,
    /// Latest the handle may sit along the track, metres.
    pub max_track_s: f64,
    /// True when the user has moved this handle, or added it.
    pub edited: bool,
    /// True for a point the user added.
    pub added: bool,
}

/// A complete racing line.
#[derive(Debug, Clone, PartialEq)]
pub struct RacingLine {
    /// Evenly spaced samples along the line, start to finish. A circuit's last meets its first.
    pub points: Vec<LinePoint>,
    /// Total line length, metres.
    pub length_m: f64,
    /// The handles that define the line's shape, in driving order.
    pub handles: Vec<LineHandle>,
}

/// A line implementation: track in, racing line out (NFR-12).
pub trait LineGenerator {
    /// Stable id, for example `"line/widest-arc"`.
    fn id(&self) -> &'static str;
    /// One-line description for the UI and logs.
    fn description(&self) -> &'static str;
    /// Builds the racing line.
    fn compute(&self, input: &LineInput<'_>) -> RacingLine;
}

#[cfg(test)]
mod tests;
