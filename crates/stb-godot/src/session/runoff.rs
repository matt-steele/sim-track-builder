//! Drivable off-track areas in the session (ground model G 4/5): what the map draws
//! for each area (its fill, boundary curve and knots), the handles that edit it (two
//! anchors on the road edge and the boundary points), and what the inspector shows
//! about the selected handle. Map coordinates are metres, x east and y south.

use stb_core::editor::kind_of;
use stb_core::ground::{GroundVertex, RunoffArea, corner_number, edge_height, knots, point_info};
use stb_core::layout::{PlanPoint, station_s};
use stb_core::pit::Side;

use super::line::to_map;
use super::{Session, describe_error};

/// Separates an area's id from the handle's part in a handle id (`a1/start`, `a1/0`).
pub const AREA_HANDLE_SEPARATOR: char = '/';
/// The handle part of an area's start anchor.
pub const START_PART: &str = "start";
/// The handle part of an area's end anchor.
pub const END_PART: &str = "end";
/// Handle kind of an anchor on the road edge.
pub const KIND_ANCHOR: &str = "anchor";
/// Handle kind of a boundary point.
pub const KIND_POINT: &str = "point";

/// One area as the map draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct AreaView {
    /// The area's id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its surface's save name (`gravel`), which the map colours it by.
    pub surface: &'static str,
    /// Its stacking layer.
    pub layer: u32,
    /// Why it does not build, or empty when it does.
    pub error: String,
    /// The filled shape (boundary then seam), empty when it does not build.
    pub ring: Vec<[f32; 2]>,
    /// The boundary curve, empty when it does not build.
    pub outer: Vec<[f32; 2]>,
    /// The knots: start anchor, boundary points, end anchor.
    pub knots: Vec<[f32; 2]>,
    /// The number of the corner it is beside (counting from 1 in lap order), or 0
    /// when the layout has no corner.
    pub corner: usize,
    /// How far along the lap its middle is, metres, which orders the list.
    pub along_m: f64,
}

/// One area handle as the map draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct AreaHandleView {
    /// Stable id: `<area>/start`, `<area>/end` or `<area>/<point index>`.
    pub id: String,
    /// [`KIND_ANCHOR`] or [`KIND_POINT`].
    pub kind: &'static str,
    /// Map position, metres.
    pub at: [f32; 2],
    /// A point's height offset, metres (zero for an anchor).
    pub height_offset_m: f64,
}

/// What the inspector shows about one handle.
#[derive(Debug, Clone, PartialEq)]
pub struct AreaHandleInfo {
    /// The area's id and name.
    pub area: String,
    /// See `area`.
    pub area_name: String,
    /// What the area is made of, in words.
    pub surface_label: &'static str,
    /// [`KIND_ANCHOR`] or [`KIND_POINT`].
    pub kind: &'static str,
    /// The handle's part: [`START_PART`], [`END_PART`] or the point's index.
    pub part: String,
    /// `left` or `right`.
    pub side: &'static str,
    /// The element it sits beside, such as `Corner 2`.
    pub element: String,
    /// Distance along the lap, metres.
    pub along_m: f64,
    /// Distance out from the road edge, metres (zero for an anchor).
    pub out_m: f64,
    /// The baseline's bank there, degrees.
    pub bank_deg: f64,
    /// Default height (an anchor's is the road edge's), metres.
    pub default_height_m: f64,
    /// The point's own height offset, metres.
    pub height_offset_m: f64,
    /// Final height, metres.
    pub height_m: f64,
}

/// Plan points as map points.
fn map_points(points: impl IntoIterator<Item = PlanPoint>) -> Vec<[f32; 2]> {
    points.into_iter().map(|(x, y)| to_map(x, y)).collect()
}

/// Vertices as map points.
fn vertex_points(list: &[GroundVertex]) -> Vec<[f32; 2]> {
    map_points(list.iter().map(GroundVertex::plan))
}

/// Splits a handle id into its area id and part.
pub(super) fn split_handle(id: &str) -> Option<(&str, &str)> {
    id.split_once(AREA_HANDLE_SEPARATOR)
}

/// A side's name for the UI.
fn side_name(side: Side) -> &'static str {
    match side {
        Side::Left => "left",
        Side::Right => "right",
    }
}

impl Session {
    /// An area's corner number and how far along the lap its middle is, metres, or
    /// `None` for a station that is not on the layout.
    fn area_place(&self, area: &RunoffArea) -> Option<(usize, f64)> {
        let (ids, layout) = (self.editor.document().ids(), self.editor.layout());
        // Step 1: both anchors as distances; on a circuit the end may be past the lap.
        let start = station_s(&area.start, ids, layout)?;
        let mut end = station_s(&area.end, ids, layout)?;
        if layout.closed && end < start {
            end += layout.length_m;
        }
        // Step 2: the middle, wrapped back onto the lap, and the corner beside it.
        let mut middle = f64::midpoint(start, end);
        if layout.closed {
            middle = middle.rem_euclid(layout.length_m);
        }
        Some((corner_number(layout, middle).unwrap_or(0), middle))
    }

    /// The areas, from the bottom of the stack to the top (the order to draw them in).
    #[must_use]
    pub fn runoff_areas(&self) -> Vec<&RunoffArea> {
        let all = self.editor.document().runoff_areas();
        let mut order: Vec<usize> = (0..all.len()).collect();
        order.sort_by_key(|&i| (all[i].layer, i));
        order.into_iter().map(|i| &all[i]).collect()
    }

    /// Area `id`, if there is one.
    pub(super) fn runoff_area(&self, id: &str) -> Option<&RunoffArea> {
        self.editor
            .document()
            .runoff_areas()
            .iter()
            .find(|a| a.id == id)
    }

    /// Every area as the map draws it, bottom of the stack first. Empty for a layout
    /// too degenerate to have road heights.
    #[must_use]
    pub fn runoff_views(&self) -> Vec<AreaView> {
        let (Ok(outlines), Ok(surface)) = (
            self.editor.runoff_outlines(),
            self.editor.elevation_baseline(),
        ) else {
            return Vec::new();
        };
        let doc = self.editor.document();
        // Knots sit past the kerbs, as the outlines do.
        let kerbs = self.editor.fitting_kerb_bands();
        let mut views: Vec<(u32, usize, AreaView)> = doc
            .runoff_areas()
            .iter()
            .zip(outlines)
            .enumerate()
            .map(|(i, (area, outline))| {
                let (error, ring, outer) = match outline {
                    Ok(o) => (
                        String::new(),
                        vertex_points(&o.ring()),
                        vertex_points(&o.outer),
                    ),
                    Err(e) => (describe_error(e), Vec::new(), Vec::new()),
                };
                let place = self.area_place(area);
                let spots = knots(area, doc.ids(), self.editor.layout(), &surface, &kerbs);
                let view = AreaView {
                    id: area.id.clone(),
                    name: area.name.clone(),
                    surface: area.surface.name(),
                    layer: area.layer,
                    error,
                    ring,
                    outer,
                    knots: spots.map(map_points).unwrap_or_default(),
                    corner: place.map_or(0, |(corner, _)| corner),
                    along_m: place.map_or(0.0, |(_, along)| along),
                };
                (area.layer, i, view)
            })
            .collect();
        // Bottom of the stack first, as `runoff_areas` orders them.
        views.sort_by_key(|v| (v.0, v.1));
        views.into_iter().map(|v| v.2).collect()
    }

    /// Every area's handles: per area its start anchor, its points in order, then its
    /// end anchor. Areas whose stations do not resolve have none.
    #[must_use]
    pub fn runoff_handles(&self) -> Vec<AreaHandleView> {
        let Ok(surface) = self.editor.elevation_baseline() else {
            return Vec::new();
        };
        let (doc, layout) = (self.editor.document(), self.editor.layout());
        let kerbs = self.editor.fitting_kerb_bands();
        let mut list = Vec::new();
        for area in self.runoff_areas() {
            let Ok(spots) = knots(area, doc.ids(), layout, &surface, &kerbs) else {
                continue;
            };
            let final_knot = spots.len() - 1;
            for (k, &(x, y)) in spots.iter().enumerate() {
                let (part, kind, height) = match k {
                    0 => (START_PART.to_owned(), KIND_ANCHOR, 0.0),
                    k if k == final_knot => (END_PART.to_owned(), KIND_ANCHOR, 0.0),
                    k => (
                        (k - 1).to_string(),
                        KIND_POINT,
                        area.points[k - 1].height_offset_m,
                    ),
                };
                list.push(AreaHandleView {
                    id: format!("{}{AREA_HANDLE_SEPARATOR}{part}", area.id),
                    kind,
                    at: to_map(x, y),
                    height_offset_m: height,
                });
            }
        }
        list
    }

    /// The id of the area handle nearest map position `at`, if one is within `radius_m`.
    #[must_use]
    pub fn runoff_handle_at(&self, at: [f64; 2], radius_m: f64) -> Option<String> {
        let distance =
            |h: &AreaHandleView| (f64::from(h.at[0]) - at[0]).hypot(f64::from(h.at[1]) - at[1]);
        self.runoff_handles()
            .into_iter()
            .map(|h| (distance(&h), h))
            .filter(|(d, _)| *d <= radius_m)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, h)| h.id)
    }

    /// The element beside centreline distance `s`, as `Corner 2`.
    fn element_label(&self, s: f64) -> String {
        let (doc, layout) = (self.editor.document(), self.editor.layout());
        let index = layout
            .element_starts
            .partition_point(|start| *start <= s)
            .saturating_sub(1);
        let kind = doc
            .element(index)
            .map(|e| kind_of(e).name())
            .unwrap_or_default();
        let mut name = kind.to_owned();
        if let Some(first) = name.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        format!("{name} {}", index + 1)
    }

    /// What the inspector shows about handle `id`, or `None` for an unknown handle or
    /// one that does not resolve.
    #[must_use]
    pub fn runoff_handle_info(&self, id: &str) -> Option<AreaHandleInfo> {
        let (area_id, part) = split_handle(id)?;
        let area = self.runoff_area(area_id)?;
        let surface = self.editor.elevation_baseline().ok()?;
        let (doc, layout) = (self.editor.document(), self.editor.layout());
        let (kind, s, out_m, bank_deg, default_m, offset_m) = match part {
            START_PART | END_PART => {
                let at = if part == START_PART {
                    &area.start
                } else {
                    &area.end
                };
                let s = station_s(at, doc.ids(), layout)?;
                let (height, slope) = edge_height(layout, &surface, area.side, s);
                (KIND_ANCHOR, s, 0.0, slope.atan().to_degrees(), height, 0.0)
            }
            index => {
                let index: usize = index.parse().ok()?;
                let info = point_info(area, index, doc.ids(), layout, &surface).ok()?;
                let offset = area.points[index].height_offset_m;
                (
                    KIND_POINT,
                    info.s,
                    info.out_m,
                    info.bank_deg,
                    info.default_height_m,
                    offset,
                )
            }
        };
        Some(AreaHandleInfo {
            area: area.id.clone(),
            area_name: area.name.clone(),
            surface_label: area.surface.label(),
            kind,
            part: part.to_owned(),
            side: side_name(area.side),
            element: self.element_label(s),
            along_m: s,
            out_m,
            bank_deg,
            default_height_m: default_m,
            height_offset_m: offset_m,
            height_m: default_m + offset_m,
        })
    }
}

#[cfg(test)]
pub(crate) mod tests;
