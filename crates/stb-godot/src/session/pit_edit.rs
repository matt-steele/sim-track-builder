//! The pit lane edits the UI makes (T-039): adding and removing the lane, dragging
//! its handles, blend points, body elements and settings. Each forwards to the editor,
//! so every one is an undo step and drags merge into one.

use serde_json::Value;
use stb_core::editor::{FieldInfo, PitFieldGroup, PitPlace, fields_of, kind_of, pit_fields};
use stb_core::layout::{offset_point, station_at};
use stb_core::pit::{AREA_OFFSET_RANGE_M, PitEnd, station_of};

use super::line::to_plan;
use super::pit::{
    BLEND_ADD_RADIUS_M, BODY_HANDLE, area_handle_end, lane_half_width, merge_side, pit_end, side_of,
};
use super::{Session, describe_error, kind};

/// How far along the track either way a merge or body drag looks for the pointer, metres.
pub const DRAG_WINDOW_M: f64 = 100.0;

/// The reason an edit needs a pit lane that builds.
fn no_build() -> String {
    "the pit lane does not build".to_owned()
}

/// Splits a blend point's handle id `entry/n1` into its end and point id.
fn blend_handle(id: &str) -> Option<(PitEnd, &str)> {
    let (end, point) = id.split_once('/')?;
    Some((pit_end(end).ok()?, point))
}

impl Session {
    /// Adds a pit lane beside main element `index`.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn add_pit_lane(&mut self, index: usize) -> Result<(), String> {
        let now = self.now();
        self.editor.add_pit_lane(index, now).map_err(describe_error)
    }

    /// Removes the pit lane.
    ///
    /// # Errors
    /// Never in practice; kept for a uniform API.
    pub fn remove_pit_lane(&mut self) -> Result<(), String> {
        let now = self.now();
        self.editor.remove_pit_lane(now).map_err(describe_error)
    }

    /// The main-track place under map position `at`: element index, fraction along it,
    /// the signed offset from the centreline (positive left) and the road's half width there, metres.
    /// The search stays within [`DRAG_WINDOW_M`] of `around_s`, so a drag keeps to its
    /// own stretch of track rather than jumping to a parallel straight; on a circuit it
    /// wraps round the start line (T-155).
    fn track_place(&self, at: [f64; 2], around_s: f64) -> Option<(usize, f64, f64, f64)> {
        let (x, y) = to_plan(at);
        let (doc, track) = (self.editor.document(), self.editor.layout());
        let (s, offset) = track.position_near(x, y, around_s, DRAG_WINDOW_M);
        let station = station_at(s, doc.ids(), track)?;
        let index = doc.ids().iter().position(|id| *id == station.element)?;
        Some((
            index,
            station.fraction,
            offset,
            track.track_at(s).half_width,
        ))
    }

    /// Drags handle `id` to map position `at`. A merge slides along the track and keeps
    /// its side unless the pointer goes past the far edge of the road; the body's start also moves toward or away from the
    /// track; a blend point moves along and across its blend. One drag is one undo step.
    ///
    /// # Errors
    /// An unknown handle, or an edit the pit lane refuses, as text for the UI.
    pub fn move_pit_handle(&mut self, id: &str, at: [f64; 2]) -> Result<(), String> {
        let now = self.now();
        if let Some((end, point)) = blend_handle(id) {
            let (along, offset) = self.blend_spot(end, at).ok_or_else(no_build)?;
            return self
                .editor
                .move_blend_point(end, point, along, offset, now)
                .map_err(describe_error);
        }
        if let Some(end) = area_handle_end(id) {
            return self.move_area_handle(end, at);
        }
        let around = self.handle_station(id)?;
        let (index, fraction, offset, road_half) = self
            .track_place(at, around)
            .ok_or("the track has no elements")?;
        let side = side_of(offset);
        if id == BODY_HANDLE {
            let spec = self
                .editor
                .document()
                .pit_lane()
                .ok_or("this track has no pit lane")?;
            // The gap is what lies between the track's edge and the body's near edge.
            let gap = (offset.abs() - road_half - lane_half_width(spec, PitEnd::Entry)).max(0.0);
            return self
                .editor
                .move_pit_anchor(index, fraction, side, gap, now)
                .map_err(describe_error);
        }
        let end = pit_end(id)?;
        let current = self
            .editor
            .document()
            .pit_lane()
            .ok_or("this track has no pit lane")?
            .merge(end)
            .at
            .side;
        let side = merge_side(current, offset, road_half);
        self.editor
            .set_pit_place(PitPlace::Merge(end), index, fraction, side, now)
            .map_err(describe_error)
    }

    /// Drags the road's join with the pit area at `end` across the area: the offset
    /// becomes how far `at` lies to the left of the area's centre line there (T-135).
    fn move_area_handle(&mut self, end: PitEnd, at: [f64; 2]) -> Result<(), String> {
        let ends = self.pit_blend_ends().ok_or_else(no_build)?;
        let offset = self
            .editor
            .document()
            .pit_lane()
            .ok_or("this track has no pit lane")?
            .merge(end)
            .area_offset_m;
        // The area's centre pose: the blend's end, moved back by the current offset.
        let end_pose = if end == PitEnd::Entry {
            ends.entry.1
        } else {
            ends.exit.0
        };
        let (cx, cy) = offset_point(&end_pose, -offset);
        let plan = to_plan(at);
        // The left normal of the heading is (-sin, cos); project the pointer onto it.
        let across =
            -(plan.0 - cx) * end_pose.heading.sin() + (plan.1 - cy) * end_pose.heading.cos();
        let clamped = across.clamp(*AREA_OFFSET_RANGE_M.start(), *AREA_OFFSET_RANGE_M.end());
        let path = if end == PitEnd::Entry {
            "/entry/areaOffsetM"
        } else {
            "/exit/areaOffsetM"
        };
        let now = self.now();
        self.editor
            .set_pit_setting(path, Value::from(clamped), now)
            .map_err(describe_error)
    }

    /// Where merge `end_name` (`entry` or `exit`) joins the track, as a line for the
    /// inspector: "Joins element 62, 85 m along it". Empty for an unknown end or no pit lane.
    #[must_use]
    pub fn pit_merge_place(&self, end_name: &str) -> String {
        let place = pit_end(end_name)
            .ok()
            .and_then(|end| self.editor.pit_merge_place(end));
        place.map_or_else(String::new, |(index, metres)| {
            format!("Joins element {}, {metres:.0} m along it", index + 1)
        })
    }

    /// The main-track distance of merge or body handle `id` now.
    fn handle_station(&self, id: &str) -> Result<f64, String> {
        let spec = self
            .editor
            .document()
            .pit_lane()
            .ok_or("this track has no pit lane")?;
        let at = if id == BODY_HANDLE {
            &spec.anchor.at
        } else {
            &spec.merge(pit_end(id)?).at
        };
        station_of(at, self.editor.document().ids(), self.editor.layout()).ok_or_else(no_build)
    }

    /// Adds a blend point where a click at map position `at` lands on the nearer blend.
    /// Returns its handle id.
    ///
    /// # Errors
    /// A click too far from both blends, or no pit lane, as text for the UI.
    pub fn add_blend_point_at(&mut self, at: [f64; 2]) -> Result<String, String> {
        let spots = [PitEnd::Entry, PitEnd::Exit].map(|end| (end, self.blend_spot(end, at)));
        let (end, (along, offset)) = spots
            .into_iter()
            .filter_map(|(end, spot)| Some((end, spot?)))
            .filter(|(_, (_, offset))| offset.abs() <= BLEND_ADD_RADIUS_M)
            .min_by(|a, b| a.1.1.abs().total_cmp(&b.1.1.abs()))
            .ok_or("click on a pit entry or exit curve to add a point")?;
        let now = self.now();
        let id = self
            .editor
            .add_blend_point(end, along, offset, now)
            .map_err(describe_error)?;
        let name = if end == PitEnd::Entry {
            "entry"
        } else {
            "exit"
        };
        Ok(format!("{name}/{id}"))
    }

    /// Removes blend point handle `id` (merges and the body's start cannot be removed).
    ///
    /// # Errors
    /// Any other handle, as text for the UI.
    pub fn remove_pit_handle(&mut self, id: &str) -> Result<(), String> {
        let (end, point) = blend_handle(id).ok_or("only blend points can be removed")?;
        let now = self.now();
        self.editor
            .remove_blend_point(end, point, now)
            .map_err(describe_error)
    }

    /// Puts the blend at end `end_name` (`entry` or `exit`) back to its default curve.
    ///
    /// # Errors
    /// An unknown end, or no pit lane, as text for the UI.
    pub fn reset_blend(&mut self, end_name: &str) -> Result<(), String> {
        let end = pit_end(end_name)?;
        let now = self.now();
        self.editor.reset_blend(end, now).map_err(describe_error)
    }

    /// Body element type names in order, empty without a pit lane.
    #[must_use]
    pub fn pit_element_kinds(&self) -> Vec<&'static str> {
        let spec = self.editor.document().pit_lane();
        spec.map(|p| p.elements.iter().map(|e| kind_of(&e.spec).name()).collect())
            .unwrap_or_default()
    }

    /// The editable fields of body element `index`, empty past the end.
    #[must_use]
    pub fn pit_element_fields(&self, index: usize) -> Vec<FieldInfo> {
        let spec = self.editor.document().pit_lane();
        spec.and_then(|p| p.elements.get(index))
            .map(|e| fields_of(&e.spec))
            .unwrap_or_default()
    }

    /// Adds a body element of type `kind_name` at `index`.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn insert_pit_element(&mut self, kind_name: &str, index: usize) -> Result<(), String> {
        let now = self.now();
        self.editor
            .insert_pit_element(kind(kind_name)?, index, now)
            .map_err(describe_error)
    }

    /// Removes body element `index`.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn remove_pit_element(&mut self, index: usize) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_pit_element(index, now)
            .map_err(describe_error)
    }

    /// Changes body element `index` to type `kind_name`.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn change_pit_kind(&mut self, index: usize, kind_name: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .change_pit_kind(index, kind(kind_name)?, now)
            .map_err(describe_error)
    }

    /// Sets one field of body element `index` by its save name.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn set_pit_field(&mut self, index: usize, name: &str, value: Value) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_pit_field(index, name, value, now)
            .map_err(describe_error)
    }

    /// The whole lane's settings (`group` = `lane`), or one merge's (`entry` or `exit`).
    #[must_use]
    pub fn pit_settings(&self, group: &str) -> Vec<FieldInfo> {
        let group = match group {
            "lane" => PitFieldGroup::Lane,
            other => match pit_end(other) {
                Ok(end) => PitFieldGroup::Merge(end),
                Err(_) => return Vec::new(),
            },
        };
        self.editor
            .document()
            .pit_lane()
            .map(|p| pit_fields(p, group))
            .unwrap_or_default()
    }

    /// Sets one pit lane setting by the path [`Session::pit_settings`] gives it.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn set_pit_setting(&mut self, path: &str, value: Value) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_pit_setting(path, value, now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
