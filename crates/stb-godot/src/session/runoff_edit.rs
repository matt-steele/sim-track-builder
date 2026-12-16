//! The drivable area edits the map and the inspector make (ground model G 4/5):
//! adding an area where the map is clicked, dragging anchors and boundary points,
//! adding a point where a boundary is clicked, and the inspector's fields. Each one
//! forwards to the editor, so every edit is an undo step and drags merge into one.

use serde_json::Value;
use stb_core::editor::{
    AreaEnd, FieldInfo, HEIGHT_OFFSET_FIELD, OFFSET_FIELD, SURFACE_FIELD, WIDTH_FIELD, area_fields,
    point_fields,
};
use stb_core::ground::{
    BoundaryPoint, MAX_OFFSET_M, MIN_OFFSET_M, RunoffArea, SurfaceKind, knots, locate_past_kerbs,
    locate_side,
};
use stb_core::layout::{Layout, PlanPoint, Station, station_at, station_s};

use super::line::to_plan;
use super::runoff::{AREA_HANDLE_SEPARATOR, END_PART, START_PART, split_handle};
use super::{Session, describe_error};

/// Half the stretch of road edge a new area covers, metres, either side of the click.
pub const NEW_AREA_HALF_SPAN_M: f64 = 25.0;
/// Least distance out a new area's boundary starts at, metres, when the click is
/// closer to the road than that.
pub const NEW_AREA_MIN_OUT_M: f64 = 5.0;
/// A click further than this from an area's boundary adds no point there, metres.
pub const POINT_ADD_RADIUS_M: f64 = 15.0;

/// The error for a handle id that names nothing.
fn no_handle(id: &str) -> String {
    format!("there is no area handle `{id}`")
}

/// The surface kind saved as `name`.
pub(super) fn surface_kind(name: &str) -> Result<SurfaceKind, String> {
    SurfaceKind::from_name(name).ok_or_else(|| format!("unknown surface `{name}`"))
}

/// Distance from `p` to the segment `a b`.
fn segment_distance(p: PlanPoint, a: PlanPoint, b: PlanPoint) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length2 = dx * dx + dy * dy;
    let t = if length2 > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.0 - (a.0 + t * dx)).hypot(p.1 - (a.1 + t * dy))
}

/// The station `s` metres along `layout`, clamped onto an open section.
pub(super) fn station(s: f64, ids: &[String], layout: &Layout) -> Result<Station, String> {
    let s = if layout.closed {
        s.rem_euclid(layout.length_m)
    } else {
        s.clamp(0.0, layout.length_m)
    };
    station_at(s, ids, layout).ok_or_else(|| "the track has no elements".to_owned())
}

impl Session {
    /// Adds an area of surface `surface_name` where map position `at` was clicked
    /// beside the track: anchors [`NEW_AREA_HALF_SPAN_M`] either side of the click on
    /// the nearer edge, and two boundary points between them out as far as the click
    /// (at least [`NEW_AREA_MIN_OUT_M`]), a trapezoid to shape from there. Returns its id.
    ///
    /// # Errors
    /// An unknown surface or an area that does not fit there, as text for the UI.
    pub fn add_runoff_area_at(
        &mut self,
        surface_name: &str,
        at: [f64; 2],
    ) -> Result<String, String> {
        let surface = surface_kind(surface_name)?;
        let (doc, layout) = (self.editor.document(), self.editor.layout());
        let (side, _) = locate_side(layout, to_plan(at));
        // Areas are measured from the kerbs' outer edge, where they start.
        let kerbs = self.editor.fitting_kerb_bands();
        let place = locate_past_kerbs(layout, &kerbs, side, to_plan(at), None);
        let out = place.out_m.clamp(NEW_AREA_MIN_OUT_M, MAX_OFFSET_M);
        let half = NEW_AREA_HALF_SPAN_M;
        let at_s = |offset: f64| station(place.s + offset, doc.ids(), layout);
        let anchors = (at_s(-half)?, at_s(half)?);
        let points = [-half / 2.0, half / 2.0]
            .into_iter()
            .map(|offset| {
                Ok(BoundaryPoint {
                    at: at_s(offset)?,
                    offset_m: out,
                    height_offset_m: 0.0,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let now = self.now();
        self.editor
            .add_runoff_area(surface, side, anchors, points, now)
            .map_err(describe_error)
    }

    /// Area `id`, or the error naming it.
    fn area_or_error(&self, id: &str) -> Result<&RunoffArea, String> {
        self.runoff_area(id)
            .ok_or_else(|| format!("there is no area `{id}`"))
    }

    /// Drags handle `id` to map position `at`. An anchor slides along its road edge;
    /// a point moves along and out from it, kept between the closest and furthest a
    /// point may sit. The search keeps to the handle's own stretch of track. One drag
    /// is one undo step.
    ///
    /// # Errors
    /// An unknown handle, or a place the area refuses, as text for the UI.
    pub fn move_runoff_handle(&mut self, id: &str, at: [f64; 2]) -> Result<(), String> {
        let (area_id, part) = split_handle(id).ok_or_else(|| no_handle(id))?;
        let area = self.area_or_error(area_id)?;
        let (doc, layout) = (self.editor.document(), self.editor.layout());
        // A point handle's part is its index; anchors have none.
        let point = match part {
            START_PART | END_PART => None,
            index => Some(index.parse::<usize>().map_err(|_| no_handle(id))?),
        };
        let current = match (part, point) {
            (_, Some(index)) => &area.points.get(index).ok_or_else(|| no_handle(id))?.at,
            (START_PART, _) => &area.start,
            _ => &area.end,
        };
        let near = station_s(current, doc.ids(), layout);
        let kerbs = self.editor.fitting_kerb_bands();
        let place = locate_past_kerbs(layout, &kerbs, area.side, to_plan(at), near);
        let to = station(place.s, doc.ids(), layout)?;
        let now = self.now();
        let result = match (part, point) {
            (_, Some(index)) => {
                let out = place.out_m.clamp(MIN_OFFSET_M, MAX_OFFSET_M);
                self.editor
                    .move_runoff_point(area_id, index, (to, out), now)
            }
            (START_PART, _) => self
                .editor
                .set_runoff_anchor(area_id, AreaEnd::Start, to, now),
            _ => self
                .editor
                .set_runoff_anchor(area_id, AreaEnd::End, to, now),
        };
        result.map_err(describe_error)
    }

    /// Adds a boundary point to area `area_id` where map position `at` was clicked
    /// near its boundary, between the two knots whose stretch the click is nearest.
    /// Returns the new point's handle id.
    ///
    /// # Errors
    /// A click too far from the boundary, or a point the area refuses, as text.
    pub fn add_runoff_point_at(&mut self, area_id: &str, at: [f64; 2]) -> Result<String, String> {
        let area = self.area_or_error(area_id)?;
        let surface = self.editor.elevation_baseline().map_err(describe_error)?;
        let (doc, layout) = (self.editor.document(), self.editor.layout());
        let kerbs = self.editor.fitting_kerb_bands();
        let spots = knots(area, doc.ids(), layout, &surface, &kerbs).map_err(describe_error)?;
        let click = to_plan(at);
        // The stretch between knots k and k + 1 nearest the click takes the new point as point k.
        let (index, distance) = spots
            .windows(2)
            .map(|w| segment_distance(click, w[0], w[1]))
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or((0, f64::INFINITY));
        if distance > POINT_ADD_RADIUS_M {
            return Err("click on the area's boundary to add a point".to_owned());
        }
        let place = locate_past_kerbs(layout, &kerbs, area.side, click, None);
        let point = BoundaryPoint {
            at: station(place.s, doc.ids(), layout)?,
            offset_m: place.out_m.clamp(MIN_OFFSET_M, MAX_OFFSET_M),
            height_offset_m: 0.0,
        };
        let now = self.now();
        self.editor
            .insert_runoff_point(area_id, index, point, now)
            .map_err(describe_error)?;
        Ok(format!("{area_id}{AREA_HANDLE_SEPARATOR}{index}"))
    }

    /// The point index a handle id names, with its area id.
    pub(super) fn point_handle(id: &str) -> Result<(&str, usize), String> {
        let (area, part) = split_handle(id).ok_or_else(|| no_handle(id))?;
        let index = part
            .parse()
            .map_err(|_| "only boundary points can be changed this way".to_owned())?;
        Ok((area, index))
    }

    /// Removes boundary point handle `id` (anchors cannot be removed).
    ///
    /// # Errors
    /// An anchor, an unknown handle or the area's last point, as text for the UI.
    pub fn remove_runoff_handle(&mut self, id: &str) -> Result<(), String> {
        let (area, index) = Self::point_handle(id)?;
        let now = self.now();
        self.editor
            .remove_runoff_point(area, index, now)
            .map_err(describe_error)
    }

    /// Removes area `id`.
    ///
    /// # Errors
    /// An unknown area, as text for the UI.
    pub fn remove_runoff_area(&mut self, id: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_runoff_area(id, now)
            .map_err(describe_error)
    }

    /// Renames area `id`.
    ///
    /// # Errors
    /// An unknown area or an unusable name, as text for the UI.
    pub fn rename_runoff_area(&mut self, id: &str, name: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .rename_runoff_area(id, name, now)
            .map_err(describe_error)
    }

    /// Moves area `id` one place up the stack (`up`) or down it.
    ///
    /// # Errors
    /// An unknown area, as text for the UI.
    pub fn shift_runoff_layer(&mut self, id: &str, up: bool) -> Result<(), String> {
        let now = self.now();
        self.editor
            .shift_runoff_layer(id, up, now)
            .map_err(describe_error)
    }

    /// Area `id`'s fields (its surface), empty for an unknown area.
    #[must_use]
    pub fn runoff_area_fields(&self, id: &str) -> Vec<FieldInfo> {
        self.runoff_area(id).map(area_fields).unwrap_or_default()
    }

    /// Point handle `id`'s fields (out from the edge, height offset), empty otherwise.
    #[must_use]
    pub fn runoff_point_fields(&self, id: &str) -> Vec<FieldInfo> {
        let Ok((area, index)) = Self::point_handle(id) else {
            return Vec::new();
        };
        let point = self.runoff_area(area).and_then(|a| a.points.get(index));
        point.map(point_fields).unwrap_or_default()
    }

    /// Sets area field `name` of area `id`: its surface, or its even width.
    ///
    /// # Errors
    /// An unknown area, field or value, as text for the UI.
    pub fn set_runoff_area_field(
        &mut self,
        id: &str,
        name: &str,
        value: &Value,
    ) -> Result<(), String> {
        let now = self.now();
        let result = match name {
            SURFACE_FIELD => {
                let surface = surface_kind(value.as_str().unwrap_or_default())?;
                self.editor.set_runoff_surface(id, surface, now)
            }
            WIDTH_FIELD => {
                let width = value
                    .as_f64()
                    .ok_or_else(|| format!("`{WIDTH_FIELD}` must be a number"))?;
                self.editor.set_runoff_width(id, width, now)
            }
            other => return Err(format!("an area has no setting `{other}`")),
        };
        result.map_err(describe_error)
    }

    /// Sets point field `name` of point handle `id`: how far out it sits, or its height offset.
    ///
    /// # Errors
    /// An unknown handle, field or value, as text for the UI.
    pub fn set_runoff_point_field(
        &mut self,
        id: &str,
        name: &str,
        value: &Value,
    ) -> Result<(), String> {
        let (area, index) = Self::point_handle(id)?;
        let number = value
            .as_f64()
            .ok_or_else(|| format!("`{name}` must be a number"))?;
        let point = self
            .area_or_error(area)?
            .points
            .get(index)
            .ok_or_else(|| no_handle(id))?;
        let at = point.at.clone();
        let now = self.now();
        let result = match name {
            OFFSET_FIELD => self
                .editor
                .move_runoff_point(area, index, (at, number), now),
            HEIGHT_OFFSET_FIELD => self.editor.set_runoff_height(area, index, number, now),
            other => return Err(format!("a boundary point has no setting `{other}`")),
        };
        result.map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
