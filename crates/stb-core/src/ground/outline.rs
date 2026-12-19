//! Resolves an area onto the built layout and the road's heights: its seam along
//! the road edge and its outer boundary, both as plan points with heights.
//!
//! Where a kerb lies along the edge, the area starts at the kerb's outer edge instead
//! (kerbs lie outside the road), and its control points are measured out from there,
//! so an area and a kerb never overlap.
//!
//! Heights (design, "Maths"):
//! - The seam takes the road edge's own height, so the area meets the road with no lip
//!   (the ground under a kerb is level with the road edge, so that holds past a kerb).
//! - A control point's default height is the edge height at its station plus the
//!   road's cross slope carried outward over its offset: `h = z_edge + d · slope`,
//!   where the slope rises towards the side the area is on. Its `height_offset_m` is
//!   added on top, so an untouched point follows later elevation edits.
//! - Between knots, heights follow a monotone cubic over arc length, which never
//!   overshoots the knots.

use super::area::RunoffArea;
use super::check::{AreaError, check_gaps, check_numbers, check_off_road, check_simple};
use super::curve::{BOUNDARY_STEP_M, smooth_curve};
use super::past_kerbs::{distance_from_edge, shift_past_kerbs};
use crate::kerb::KerbBands;
use crate::layout::{Layout, PlanPoint, Station, offset_point, station_s};
use crate::pit::Side;
use crate::surface::{Ends, MonotoneCubic, RoadSurface};

mod many;
pub use many::outlines;

/// A point on an area's outline: plan position and height, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundVertex {
    /// East, metres.
    pub x: f64,
    /// North, metres.
    pub y: f64,
    /// Height, metres.
    pub height_m: f64,
}

impl GroundVertex {
    /// The plan position.
    #[must_use]
    pub fn plan(&self) -> PlanPoint {
        (self.x, self.y)
    }
}

/// An area resolved onto the layout.
#[derive(Debug, Clone, PartialEq)]
pub struct AreaOutline {
    /// The area's id.
    pub id: String,
    /// What it is made of.
    pub surface: super::SurfaceKind,
    /// Its stacking layer.
    pub layer: u32,
    /// The road edge (a kerb's outer edge where there is one) from the start anchor to
    /// the end anchor, in driving order.
    pub seam: Vec<GroundVertex>,
    /// The boundary curve from the start anchor to the end anchor. Its ends are the
    /// seam's ends.
    pub outer: Vec<GroundVertex>,
}

/// The layer of a cutout: above every area, so it always wins the triangles it covers.
pub const CUTOUT_LAYER: u32 = u32::MAX;

impl AreaOutline {
    /// A cutout: the ground inside `ring` (a road lying on the ground, such as the pit
    /// lane) belongs to that road, not to any area. It is triangulated with the areas
    /// so the areas end exactly on the road's edge, with the road's own vertices and
    /// heights, and then left out of the mesh (T-212, T-213).
    #[must_use]
    pub fn cutout(id: &str, ring: Vec<GroundVertex>) -> Self {
        Self {
            id: id.to_string(),
            surface: super::SurfaceKind::Asphalt,
            layer: CUTOUT_LAYER,
            seam: Vec::new(),
            outer: ring,
        }
    }

    /// Whether this is a [`Self::cutout`] rather than an area.
    #[must_use]
    pub fn is_cutout(&self) -> bool {
        self.layer == CUTOUT_LAYER
    }

    /// The indices in [`Self::ring`] of the outer boundary's vertices between the two
    /// anchors: the only ones that may move. Anchors and the seam hold the road's height;
    /// a cutout's ring is the road's own edge, so none of it moves.
    #[must_use]
    pub fn outer_interior(&self) -> std::ops::Range<usize> {
        if self.is_cutout() {
            return 0..0;
        }
        1..self.outer.len().saturating_sub(1)
    }

    /// The closed polygon: the outer boundary, then the seam back to the start (the
    /// shared anchors appear once each).
    #[must_use]
    pub fn ring(&self) -> Vec<GroundVertex> {
        let back = self.seam.iter().rev().skip(1);
        let back = back.take(self.seam.len().saturating_sub(2));
        self.outer.iter().copied().chain(back.copied()).collect()
    }
}

/// One road edge of a layout with its heights and the kerbs along it.
pub(super) struct Edge<'a> {
    /// The built layout.
    pub(super) layout: &'a Layout,
    /// The road's heights.
    pub(super) surface: &'a dyn RoadSurface,
    /// The kerbs, measured along the layout from its start; areas start past them.
    pub(super) kerbs: &'a KerbBands,
    /// Which edge.
    pub(super) side: Side,
}

impl Edge<'_> {
    /// `s` brought into the lap on a circuit (an open section's ends are real places).
    pub(super) fn lap(&self, s: f64) -> f64 {
        if self.layout.closed {
            s.rem_euclid(self.layout.length_m)
        } else {
            s
        }
    }

    /// The plan point `out_m` metres outward from the edge at `s`, measured from the
    /// outer edge of any kerb there. Far from the road the kerb no longer counts
    /// ([`distance_from_edge`]), so its taper puts no step in a distant boundary.
    pub(super) fn point(&self, s: f64, out_m: f64) -> PlanPoint {
        let kerb = self.kerbs.width_at(self.side, self.lap(s));
        self.road_point(s, distance_from_edge(kerb, out_m))
    }

    /// The plan point `out_m` metres outward from the road edge itself at `s`.
    pub(super) fn road_point(&self, s: f64, out_m: f64) -> PlanPoint {
        let sample = self.layout.track_at(self.lap(s));
        offset_point(&sample.pose, self.side.sign() * (sample.half_width + out_m))
    }

    /// The edge's height at `s` (banking and profile included) and the road's rise
    /// per metre outward across it at that edge.
    pub(super) fn height(&self, s: f64) -> (f64, f64) {
        // Lateral offsets are positive to the left; the slopes rise to the left.
        let s = self.lap(s);
        let half = self.layout.track_at(s).half_width;
        let lateral = self.side.sign() * half;
        let edge = self.surface.height(s, lateral, half, half);
        let slope = self.surface.section(s).cross_slope(half, half)
            + self.surface.profile(s).slope_at(lateral, half, half);
        (edge, self.side.sign() * slope)
    }

    /// The edge point at `s` as an outline vertex.
    pub(super) fn vertex(&self, s: f64) -> GroundVertex {
        let (x, y) = self.point(s, 0.0);
        GroundVertex {
            x,
            y,
            height_m: self.height(s).0,
        }
    }
}

/// The centreline distance of `station`, or the error naming its missing element.
pub(super) fn resolve_s(
    station: &Station,
    ids: &[String],
    layout: &Layout,
) -> Result<f64, AreaError> {
    station_s(station, ids, layout)
        .ok_or_else(|| AreaError::UnknownElement(station.element.clone()))
}

/// The area's stretch of road edge, `(from, to)` metres with `to > from`. On a circuit
/// it may run through the start line, so `to` can pass the lap length.
fn span(area: &RunoffArea, ids: &[String], layout: &Layout) -> Result<(f64, f64), AreaError> {
    let from = resolve_s(&area.start, ids, layout)?;
    let mut to = resolve_s(&area.end, ids, layout)?;
    if layout.closed {
        // Wrap so the end is ahead of the start, less than a lap on.
        from_lap(&mut to, from, layout.length_m);
    }
    let length = to - from;
    let room = if layout.closed {
        layout.length_m - MIN_SPAN_GAP
    } else {
        f64::INFINITY
    };
    if length >= super::MIN_SPAN_M && length <= room {
        Ok((from, to))
    } else {
        Err(AreaError::TooShort)
    }
}

/// Least a circuit's area must leave of the lap, metres, so its two anchors stay apart.
const MIN_SPAN_GAP: f64 = super::MIN_SPAN_M;

/// Moves `to` by whole laps so it lies in `(from, from + lap]`.
fn from_lap(to: &mut f64, from: f64, lap: f64) {
    *to = from + (*to - from).rem_euclid(lap);
    if *to <= from {
        *to += lap;
    }
}

/// The seam: edge vertices about [`BOUNDARY_STEP_M`] apart from `from` to `to`, plus
/// one at every bend in a kerb's outer edge on the way ([`seam_distances`]).
fn seam(edge: &Edge, from: f64, to: f64) -> Vec<GroundVertex> {
    seam_distances(edge, from, to)
        .into_iter()
        .map(|s| edge.vertex(s))
        .collect()
}

/// Closest a regular seam vertex may be to a kerb bend's, metres; nearer ones go.
const BEND_CLEARANCE_M: f64 = BOUNDARY_STEP_M / 4.0;

/// The distances of the seam's vertices: evenly spaced from `from` to `to`, with the
/// kerbs' bends on that edge added (the kerb meshes have a vertex at each, and the
/// edge is straight only between them, so the area meets the kerb exactly).
fn seam_distances(edge: &Edge, from: f64, to: f64) -> Vec<f64> {
    // Step 1: the even spacing.
    let count = ((to - from) / BOUNDARY_STEP_M).ceil().max(1.0) as usize;
    let step = (to - from) / count as f64;
    let mut out: Vec<f64> = (0..=count).map(|k| from + k as f64 * step).collect();
    // Step 2: the bends inside the stretch, counted on from `from` round a circuit.
    let lap = edge.layout.length_m;
    let bends: Vec<f64> = edge
        .kerbs
        .bends(edge.side)
        .into_iter()
        .map(|b| {
            if edge.layout.closed {
                from + (b - from).rem_euclid(lap)
            } else {
                b
            }
        })
        .filter(|&b| b > from + BEND_CLEARANCE_M && b < to - BEND_CLEARANCE_M)
        .collect();
    // Step 3: drop even vertices crowding a bend (never the anchors), then merge.
    let last = out.len() - 1;
    let mut index = 0;
    out.retain(|&s| {
        let keep =
            index == 0 || index == last || bends.iter().all(|b| (s - b).abs() >= BEND_CLEARANCE_M);
        index += 1;
        keep
    });
    out.extend(bends);
    out.sort_by(f64::total_cmp);
    out
}

/// The outer boundary through the anchors and control points, with heights.
fn outer(
    area: &RunoffArea,
    edge: &Edge,
    (from, to): (f64, f64),
    ids: &[String],
) -> Result<Vec<GroundVertex>, AreaError> {
    // Knots: the start anchor, each control point, the end anchor, with their heights,
    // first laid out from the road edge itself (the kerbs come in at the end).
    let mut knots = vec![(edge.road_point(from, 0.0), edge.height(from).0)];
    let mut along = vec![from];
    for p in &area.points {
        let s = resolve_s(&p.at, ids, edge.layout)?;
        let (base, slope) = edge.height(s);
        let height = base + p.offset_m * slope + p.height_offset_m;
        knots.push((edge.road_point(s, p.offset_m), height));
        along.push(s);
    }
    knots.push((edge.road_point(to, 0.0), edge.height(to).0));
    along.push(to);
    let plan: Vec<PlanPoint> = knots.iter().map(|k| k.0).collect();
    check_gaps(&plan)?;
    let (samples, at_knot) = smooth_curve(&plan, BOUNDARY_STEP_M);
    // Heights over arc length through the knots.
    let mut arc = vec![0.0; samples.len()];
    for i in 1..samples.len() {
        let (a, b) = (samples[i - 1], samples[i]);
        arc[i] = arc[i - 1] + (a.0 - b.0).hypot(a.1 - b.1);
    }
    let curve_knots: Vec<(f64, f64)> = at_knot
        .iter()
        .zip(&knots)
        .map(|(&i, k)| (arc[i], k.1))
        .collect();
    let heights =
        MonotoneCubic::new(&curve_knots, Ends::Clamped).map_err(|_| AreaError::PointsTooClose)?;
    // Move the whole boundary out past the kerbs, each sample by the kerb beside it.
    let samples = shift_past_kerbs(edge, samples, &at_knot, &along);
    Ok(samples
        .iter()
        .zip(&arc)
        .map(|(&(x, y), &a)| GroundVertex {
            x,
            y,
            height_m: heights.value(a),
        })
        .collect())
}

/// Resolves `area` onto `layout` (whose element ids are `ids`) with the road heights
/// of `surface` and the `kerbs` along it (measured from the layout's start), and
/// checks it can be built.
///
/// # Errors
/// An [`AreaError`] saying what is wrong with the area.
pub fn outline(
    area: &RunoffArea,
    ids: &[String],
    layout: &Layout,
    surface: &dyn RoadSurface,
    kerbs: &KerbBands,
) -> Result<AreaOutline, AreaError> {
    check_numbers(area)?;
    let edge = Edge {
        layout,
        surface,
        kerbs,
        side: area.side,
    };
    let range = span(area, ids, layout)?;
    let outline = AreaOutline {
        id: area.id.clone(),
        surface: area.surface,
        layer: area.layer,
        seam: seam(&edge, range.0, range.1),
        outer: outer(area, &edge, range, ids)?,
    };
    // The boundary must stay off every road and never cross itself or the seam.
    let plan: Vec<PlanPoint> = outline.outer.iter().map(GroundVertex::plan).collect();
    check_off_road(&plan, layout)?;
    let ring: Vec<PlanPoint> = outline.ring().iter().map(GroundVertex::plan).collect();
    check_simple(&ring)?;
    Ok(outline)
}

#[cfg(test)]
mod bend_tests;
#[cfg(test)]
mod cutout_tests;
#[cfg(test)]
mod edge_tests;
#[cfg(test)]
mod tests;
