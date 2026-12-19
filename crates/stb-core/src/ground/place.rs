//! Where an area's knots sit on the map, what the editor shows about one of them,
//! and the reverse: the station and outward offset a map position stands for. The
//! editing tools (ground model G 4/5) are built on these, so the map and the export
//! always agree on where a point is. An area's offsets are measured from the outer
//! edge of any kerb along the road ([`locate_past_kerbs`]), as its outline is.

use super::area::RunoffArea;
use super::check::AreaError;
use super::outline::{Edge, resolve_s};
use super::past_kerbs::out_from_distance;
use crate::kerb::KerbBands;
use crate::layout::{Layout, PlanPoint};
use crate::pit::Side;
use crate::surface::RoadSurface;

/// How far along the track either way a drag looks for the pointer, metres, so a
/// point keeps to its own leg of a hairpin rather than jumping to a parallel one.
pub const LOCATE_WINDOW_M: f64 = 100.0;

/// What the editor shows about one control point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointInfo {
    /// Centreline distance of the place it is measured from, metres.
    pub s: f64,
    /// How far out from the road edge, metres.
    pub out_m: f64,
    /// The road edge's baseline height there, metres.
    pub edge_height_m: f64,
    /// The baseline's bank there, degrees, rising towards the area's side.
    pub bank_deg: f64,
    /// Its default height: the edge height with the bank carried out, metres.
    pub default_height_m: f64,
    /// Its height with its own offset added, metres.
    pub height_m: f64,
}

/// A map position measured from one road edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgePlace {
    /// Centreline distance of the nearest place on the track, metres.
    pub s: f64,
    /// Distance out from the edge, metres; negative over the road or past it.
    pub out_m: f64,
}

/// The edge on `side` of `layout` with the heights of `surface`; with no `kerbs`,
/// the bare road edge.
fn edge<'a>(
    layout: &'a Layout,
    surface: &'a dyn RoadSurface,
    kerbs: &'a KerbBands,
    side: Side,
) -> Edge<'a> {
    Edge {
        layout,
        surface,
        kerbs,
        side,
    }
}

/// The plan positions of `area`'s knots: the start anchor, each control point in
/// order, then the end anchor. They are where the boundary curve passes through,
/// measured past the `kerbs` (from the layout's start) as the outline is.
///
/// # Errors
/// [`AreaError::UnknownElement`] for a station on an element the layout lacks.
pub fn knots(
    area: &RunoffArea,
    ids: &[String],
    layout: &Layout,
    surface: &dyn RoadSurface,
    kerbs: &KerbBands,
) -> Result<Vec<PlanPoint>, AreaError> {
    let edge = edge(layout, surface, kerbs, area.side);
    let mut out = vec![edge.point(resolve_s(&area.start, ids, layout)?, 0.0)];
    for p in &area.points {
        out.push(edge.point(resolve_s(&p.at, ids, layout)?, p.offset_m));
    }
    out.push(edge.point(resolve_s(&area.end, ids, layout)?, 0.0));
    Ok(out)
}

/// The baseline height of the road edge on `side` at `s`, metres, and the road's
/// rise per metre outward across that edge.
#[must_use]
pub fn edge_height(layout: &Layout, surface: &dyn RoadSurface, side: Side, s: f64) -> (f64, f64) {
    // Heights come from the road edge alone; kerbs do not change them.
    edge(layout, surface, &KerbBands::default(), side).height(s)
}

/// What the editor shows about control point `index` of `area`.
///
/// # Errors
/// [`AreaError::PointCount`] past the last point, or [`AreaError::UnknownElement`].
pub fn point_info(
    area: &RunoffArea,
    index: usize,
    ids: &[String],
    layout: &Layout,
    surface: &dyn RoadSurface,
) -> Result<PointInfo, AreaError> {
    let point = area.points.get(index).ok_or(AreaError::PointCount)?;
    let s = resolve_s(&point.at, ids, layout)?;
    let (edge_height_m, slope) = edge_height(layout, surface, area.side, s);
    let default_height_m = edge_height_m + point.offset_m * slope;
    Ok(PointInfo {
        s,
        out_m: point.offset_m,
        edge_height_m,
        bank_deg: slope.atan().to_degrees(),
        default_height_m,
        height_m: default_height_m + point.height_offset_m,
    })
}

/// The stretches of centreline a search near `near` covers: one window, split in two
/// where it runs through a circuit's start line. The whole layout with no `near`.
fn windows(layout: &Layout, near: Option<f64>) -> Vec<(f64, f64)> {
    let Some(s) = near else {
        return vec![(0.0, layout.length_m)];
    };
    let (from, to) = (s - LOCATE_WINDOW_M, s + LOCATE_WINDOW_M);
    let lap = layout.length_m;
    if !layout.closed || (from >= 0.0 && to <= lap) || to - from >= lap {
        return vec![(from.max(0.0), to.min(lap))];
    }
    // The window runs off one end of the lap and comes back on at the other.
    if from < 0.0 {
        vec![(0.0, to), (from + lap, lap)]
    } else {
        vec![(from, lap), (0.0, to - lap)]
    }
}

/// The track position of `at`: centreline distance and signed offset (positive left),
/// searching near `near` when given (see [`LOCATE_WINDOW_M`]).
pub(super) fn track_position(layout: &Layout, at: PlanPoint, near: Option<f64>) -> (f64, f64) {
    // Each window gives a candidate; the one whose centre point is nearest wins.
    let gap = |&(s, _): &(f64, f64)| {
        let pose = layout.track_at(s).pose;
        (pose.x - at.0).hypot(pose.y - at.1)
    };
    windows(layout, near)
        .into_iter()
        .map(|range| layout.position_of(at.0, at.1, Some(range)))
        .min_by(|a, b| gap(a).total_cmp(&gap(b)))
        .unwrap_or((0.0, 0.0))
}

/// Map position `at` measured from the road edge on `side`, searching near `near`
/// (a centreline distance) when given.
#[must_use]
pub fn locate(layout: &Layout, side: Side, at: PlanPoint, near: Option<f64>) -> EdgePlace {
    let (s, offset) = track_position(layout, at, near);
    EdgePlace {
        s,
        out_m: side.sign() * offset - layout.track_at(s).half_width,
    }
}

/// Map position `at` measured from the outer edge of the kerbs on `side` (the road
/// edge where there is none), as an area's control points are, searching near `near`
/// when given. `kerbs` is measured from the layout's start.
#[must_use]
pub fn locate_past_kerbs(
    layout: &Layout,
    kerbs: &KerbBands,
    side: Side,
    at: PlanPoint,
    near: Option<f64>,
) -> EdgePlace {
    let place = locate(layout, side, at, near);
    EdgePlace {
        out_m: out_from_distance(kerbs.width_at(side, place.s), place.out_m),
        ..place
    }
}

/// The side of the track `at` lies on, and the position measured from that edge.
#[must_use]
pub fn locate_side(layout: &Layout, at: PlanPoint) -> (Side, EdgePlace) {
    let (_, offset) = track_position(layout, at, None);
    let side = if offset >= 0.0 {
        Side::Left
    } else {
        Side::Right
    };
    (side, locate(layout, side, at, None))
}

#[cfg(test)]
mod tests;
