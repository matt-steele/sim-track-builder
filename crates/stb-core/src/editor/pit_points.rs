//! Editing where the pit lane meets the track, its settings and its blend points
//! (T-039). Merges can sit on either side of the track and slide along it; blend
//! points are added, moved and removed like racing line points (LINE-3).

use serde_json::Value;

use super::document::{Document, EditError};
use crate::layout::Station;
use crate::pit::{BlendPoint, DEFAULT_COLUMNS, PitEnd, PitLaneSpec, Side, TrackPoint};

/// The pit lane settings [`Document::set_pit_setting`] accepts, as JSON pointers into
/// the pit lane's save form. Places, elements and blend points have their own edits.
pub const PIT_SETTINGS: [&str; 44] = [
    BODY_SIDE_SETTING,
    "/anchor/gapM",
    "/anchor/headingDeg",
    "/entry/at/side",
    "/entry/taperM",
    "/entry/flareM",
    "/entry/widthM",
    "/entry/areaTaperM",
    "/entry/leaveDeg",
    "/entry/areaOffsetM",
    "/entry/clearanceM",
    "/entry/bridge/deckThicknessM",
    "/entry/bridge/parapetHeightM",
    "/entry/bridge/abutmentM",
    "/entry/bridge/pierSpacingM",
    "/entry/bridge/pierWidthM",
    "/exit/at/side",
    "/exit/taperM",
    "/exit/flareM",
    "/exit/widthM",
    "/exit/areaTaperM",
    "/exit/leaveDeg",
    "/exit/areaOffsetM",
    "/exit/clearanceM",
    "/exit/bridge/deckThicknessM",
    "/exit/bridge/parapetHeightM",
    "/exit/bridge/abutmentM",
    "/exit/bridge/pierSpacingM",
    "/exit/bridge/pierWidthM",
    "/boxes/count",
    "/boxes/firstM",
    "/boxes/spacingM",
    "/boxes/side",
    COLUMNS_SETTING,
    "/limiter/speedKmh",
    "/limiter/startM",
    "/limiter/endM",
    PROFILE_SETTING,
    BODY_WIDTH_SETTING,
    "/markings/lineWidthM",
    "/markings/hotLaneM",
    "/markings/secondaryLaneM",
    "/markings/boxLengthM",
    "/markings/boxWidthM",
];
/// The number of columns of pit boxes, which a save leaves out at its default of one.
const COLUMNS_SETTING: &str = "/boxes/columns";
/// The key of the columns setting inside the saved `boxes` object.
const COLUMNS_KEY: &str = "columns";
/// The side of the track the body is on; its merges and boxes on that side go with it.
pub const BODY_SIDE_SETTING: &str = "/anchor/at/side";
/// The pit lane's cross-section setting (a [`ProfilePreset`](crate::surface::ProfilePreset) id).
pub const PROFILE_SETTING: &str = "/profile";
/// The width of the whole pit area: one number that sets every body element's width.
/// It is not in the save form (each element keeps its own width), so it is handled apart.
pub const BODY_WIDTH_SETTING: &str = "/bodyWidthM";
/// Prefix of blend point ids (`n1`, `n2`, ...).
const BLEND_ID_PREFIX: &str = "n";

/// Which of the pit lane's places on the main track.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PitPlace {
    /// Where the body starts.
    Body,
    /// A merge: the entry or the exit.
    Merge(PitEnd),
}

/// `spec` with the setting at `path` changed to `value`, read back through its save form.
fn with_setting(spec: &PitLaneSpec, path: &str, value: Value) -> Result<PitLaneSpec, EditError> {
    let bad = |why: String| EditError::BadField(why);
    if !PIT_SETTINGS.contains(&path) {
        return Err(bad(format!("the pit lane has no setting `{path}`")));
    }
    if path == BODY_WIDTH_SETTING {
        return with_body_width(spec, &value);
    }
    if path == BODY_SIDE_SETTING {
        let side: Side =
            serde_json::from_value(value).map_err(|e| bad(format!("bad side: {e}")))?;
        return Ok(spec.with_body_side(side));
    }
    // The pit lane always writes as JSON, and every listed setting is present in it.
    let mut form = serde_json::to_value(spec).unwrap_or_default();
    // A setting at its default may be left out of the save (a single column of boxes): put it back.
    if let (Some(boxes), true) = (form.pointer_mut("/boxes"), path == COLUMNS_SETTING) {
        boxes[COLUMNS_KEY] = Value::from(DEFAULT_COLUMNS);
    }
    if let Some(slot) = form.pointer_mut(path) {
        *slot = whole_if_counted(slot, value);
    }
    serde_json::from_value(form).map_err(|e| bad(format!("bad value for `{path}`: {e}")))
}

/// `spec` with every body element at the width `value` names.
fn with_body_width(spec: &PitLaneSpec, value: &Value) -> Result<PitLaneSpec, EditError> {
    let width = value
        .as_f64()
        .ok_or_else(|| EditError::BadField(format!("bad value for `{BODY_WIDTH_SETTING}`")))?;
    let mut next = spec.clone();
    for element in &mut next.elements {
        element.spec.set_width_m(width);
    }
    Ok(next)
}

/// `value` as a whole number when the setting it replaces is one (a count) and it has
/// no fraction, since sliders send every number as a float.
fn whole_if_counted(current: &Value, value: Value) -> Value {
    match value.as_f64() {
        Some(v) if current.is_u64() && v >= 0.0 && v.fract() == 0.0 => Value::from(v as u64),
        _ => value,
    }
}

/// The next free blend point id in `points`: one past the largest `n<number>`.
fn next_blend_id(points: &[BlendPoint]) -> String {
    let used = points
        .iter()
        .filter_map(|p| p.id.strip_prefix(BLEND_ID_PREFIX)?.parse::<u64>().ok());
    format!("{BLEND_ID_PREFIX}{}", used.max().unwrap_or(0) + 1)
}

/// The blend point `id` in `points`, to change.
fn blend_point<'a>(
    points: &'a mut [BlendPoint],
    id: &str,
) -> Result<&'a mut BlendPoint, EditError> {
    points
        .iter_mut()
        .find(|p| p.id == id)
        .ok_or_else(|| EditError::BadField(format!("there is no blend point {id}")))
}

impl Document {
    /// Moves one of the pit lane's places to main element `index`, `fraction` along it,
    /// on `side` of the track. A merge on the other side from the body crosses the track.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`], or the pit lane's checks (such as a fraction past 0 to 1).
    pub fn set_pit_place(
        &mut self,
        place: PitPlace,
        index: usize,
        fraction: f64,
        side: Side,
    ) -> Result<(), EditError> {
        self.element(index)?;
        let element = self.ids[index].clone();
        self.edit_pit(|pit| {
            let at = match place {
                PitPlace::Body => &mut pit.anchor.at,
                PitPlace::Merge(end) => &mut pit.merge_mut(end).at,
            };
            *at = TrackPoint {
                station: Station { element, fraction },
                side,
            };
            Ok(())
        })
    }

    /// Moves the body's start to main element `index`, `fraction` along it, on `side`,
    /// `gap_m` off the track edge: what dragging the body's handle does, in one edit.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`], or the pit lane's checks.
    pub fn set_pit_anchor(
        &mut self,
        index: usize,
        fraction: f64,
        side: Side,
        gap_m: f64,
    ) -> Result<(), EditError> {
        self.element(index)?;
        let element = self.ids[index].clone();
        self.edit_pit(|pit| {
            pit.anchor.at = TrackPoint {
                station: Station { element, fraction },
                side,
            };
            pit.anchor.gap_m = gap_m;
            Ok(())
        })
    }

    /// Sets one pit lane setting, named by its path in [`PIT_SETTINGS`].
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown setting or a wrong type, or the pit lane's checks.
    pub fn set_pit_setting(&mut self, path: &str, value: Value) -> Result<(), EditError> {
        self.edit_pit(|pit| {
            *pit = with_setting(pit, path, value)?;
            Ok(())
        })
    }

    /// Adds a control point to the blend at `end`, `along` it (0 to 1) and `offset_m`
    /// to its left. Returns the new point's id.
    ///
    /// # Errors
    /// The pit lane's checks (such as `along` too near an end).
    pub fn add_blend_point(
        &mut self,
        end: PitEnd,
        along: f64,
        offset_m: f64,
    ) -> Result<String, EditError> {
        self.edit_pit(|pit| {
            let points = &mut pit.merge_mut(end).points;
            let id = next_blend_id(points);
            points.push(BlendPoint {
                id: id.clone(),
                along,
                offset_m,
            });
            Ok(id)
        })
    }

    /// Moves blend point `id` of the blend at `end`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id, or the pit lane's checks.
    pub fn move_blend_point(
        &mut self,
        end: PitEnd,
        id: &str,
        along: f64,
        offset_m: f64,
    ) -> Result<(), EditError> {
        self.edit_pit(|pit| {
            let point = blend_point(&mut pit.merge_mut(end).points, id)?;
            (point.along, point.offset_m) = (along, offset_m);
            Ok(())
        })
    }

    /// Removes blend point `id` of the blend at `end`; nothing happens for an unknown id.
    ///
    /// # Errors
    /// [`EditError::BadField`] when the track has no pit lane.
    pub fn remove_blend_point(&mut self, end: PitEnd, id: &str) -> Result<(), EditError> {
        self.edit_pit(|pit| {
            pit.merge_mut(end).points.retain(|p| p.id != id);
            Ok(())
        })
    }

    /// Removes every control point of the blend at `end`, back to its default curve.
    ///
    /// # Errors
    /// [`EditError::BadField`] when the track has no pit lane.
    pub fn reset_blend(&mut self, end: PitEnd) -> Result<(), EditError> {
        self.edit_pit(|pit| {
            pit.merge_mut(end).points.clear();
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests;
