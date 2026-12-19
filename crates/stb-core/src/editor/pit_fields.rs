//! The pit lane's editable settings described like element fields (T-039), so the
//! Godot UI builds its controls from them and hard-codes no label or limit (NFR-18).
//! Field names are the paths [`Document::set_pit_setting`](super::Document::set_pit_setting) takes.

use serde_json::Value;

mod bridge;

use super::fields::{Control, FieldInfo};
use super::pit_points::{BODY_WIDTH_SETTING, PROFILE_SETTING};
use crate::layout::{MAX_WIDTH_M, MIN_WIDTH_M};
use crate::pit::{
    AREA_OFFSET_RANGE_M, AREA_TAPER_RANGE_M, BOX_LENGTH_RANGE_M, BOX_SPACING_RANGE_M,
    BOX_WIDTH_RANGE_M, CLEARANCE_RANGE_M, HEADING_RANGE_DEG, LEAVE_RANGE_DEG, LINE_WIDTH_RANGE_M,
    MARKING_LANE_RANGE_M, PitEnd, PitLaneSpec, SPEED_RANGE_KMH,
};
use crate::scene::MAX_SLOTS;
use crate::surface::ProfilePreset;

/// Which group of pit lane settings: the whole lane, or one merge's attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PitFieldGroup {
    /// Where the body sits, the boxes and the limiter (the left column's card).
    Lane,
    /// One merge: its side of the track, its width and its taper (the inspector, when selected).
    Merge(PitEnd),
}

/// Sides of the track or lane, as save value and label.
const SIDES: &[(&str, &str)] = &[("left", "Left"), ("right", "Right")];
/// Slider top for distances that may also be typed longer, metres.
const DISTANCE_SLIDER_MAX_M: f64 = 200.0;
/// Slider top for a merge's taper, flare and taper into the pit area, metres; the
/// field also takes a typed value up to the merge's own limit.
const MERGE_SLIDER_MAX_M: f64 = 1000.0;
/// Slider top for the gap to the track, metres; a larger gap may be typed.
const GAP_SLIDER_MAX_M: f64 = 100.0;
/// Slider steps: half metres, whole metres, degrees, km/h and boxes.
const HALF_METRE: f64 = 0.5;
/// Step of the painted line width, metres.
const LINE_STEP_M: f64 = 0.01;
/// A whole metre or degree.
const WHOLE: f64 = 1.0;
/// Speed limit step, km/h.
const SPEED_STEP_KMH: f64 = 5.0;
/// Units shown after numbers.
const METRES: &str = "m";
/// Degrees.
const DEGREES: &str = "°";
/// Kilometres per hour.
const KMH: &str = "km/h";
/// No unit (a count).
const NO_UNIT: &str = "";

/// A slider from `min` to `max` in `step`s, with `unit` and unlabelled ends.
const fn slider(min: f64, max: f64, step: f64, unit: &'static str) -> Control {
    Control::Slider {
        min,
        max,
        step,
        unit,
        ends: ("", ""),
    }
}

/// A row of the settings table: `(path, label, control)`.
type Row = (&'static str, &'static str, Control);

/// The cross-sections a pit lane offers: a camber would leave one edge standing proud of
/// the ground beside the track, so only flat and crowned are offered.
const PIT_PROFILES: [ProfilePreset; 2] = [ProfilePreset::Flat, ProfilePreset::Crowned];

/// The cross-section choices: each preset's save id and label.
fn profile_choices() -> &'static [(&'static str, &'static str)] {
    // Built once: the presets' ids and labels never change while the app runs.
    static CHOICES: std::sync::OnceLock<Vec<(&'static str, &'static str)>> =
        std::sync::OnceLock::new();
    CHOICES.get_or_init(|| PIT_PROFILES.iter().map(|p| (p.id(), p.label())).collect())
}

/// Where the body sits and its speed limit, in card order.
fn place_rows() -> Vec<Row> {
    let shift = slider(-DISTANCE_SLIDER_MAX_M, DISTANCE_SLIDER_MAX_M, WHOLE, METRES);
    let (heading, speed) = (&HEADING_RANGE_DEG, &SPEED_RANGE_KMH);
    vec![
        (
            "/anchor/at/side",
            "Side of the track",
            Control::Choice(SIDES),
        ),
        (
            "/anchor/gapM",
            "Gap to the track",
            slider(0.0, GAP_SLIDER_MAX_M, HALF_METRE, METRES),
        ),
        (
            "/anchor/headingDeg",
            "Body turn",
            slider(*heading.start(), *heading.end(), WHOLE, DEGREES),
        ),
        (
            "/limiter/speedKmh",
            "Speed limit",
            slider(*speed.start(), *speed.end(), SPEED_STEP_KMH, KMH),
        ),
        (
            BODY_WIDTH_SETTING,
            "Pit area width",
            slider(MIN_WIDTH_M, MAX_WIDTH_M, HALF_METRE, METRES),
        ),
        (
            PROFILE_SETTING,
            "Pit area cross-section",
            Control::Choice(profile_choices()),
        ),
        ("/limiter/startM", "Limit starts (from body start)", shift),
        ("/limiter/endM", "Limit ends (from body end)", shift),
    ]
}

/// The pit boxes, in card order.
fn box_rows() -> Vec<Row> {
    let (spacing, length, width) = (
        &BOX_SPACING_RANGE_M,
        &BOX_LENGTH_RANGE_M,
        &BOX_WIDTH_RANGE_M,
    );
    vec![
        (
            "/boxes/count",
            "Pit boxes",
            slider(1.0, MAX_SLOTS as f64, WHOLE, NO_UNIT),
        ),
        (
            "/boxes/firstM",
            "First box (from body start)",
            slider(0.0, DISTANCE_SLIDER_MAX_M, WHOLE, METRES),
        ),
        (
            "/boxes/spacingM",
            "Row spacing (front to front)",
            slider(*spacing.start(), *spacing.end(), HALF_METRE, METRES),
        ),
        (
            "/markings/boxLengthM",
            "Box length",
            slider(*length.start(), *length.end(), HALF_METRE, METRES),
        ),
        (
            "/markings/boxWidthM",
            "Box width",
            slider(*width.start(), *width.end(), HALF_METRE, METRES),
        ),
        ("/boxes/side", "Garage side", Control::Choice(SIDES)),
    ]
}

/// The painted markings, in card order (T-136). A width of zero leaves that marking out.
fn marking_rows() -> Vec<Row> {
    let (width_range, lane_range) = (&LINE_WIDTH_RANGE_M, &MARKING_LANE_RANGE_M);
    vec![
        (
            "/markings/lineWidthM",
            "Marking line width (0 = none)",
            slider(
                *width_range.start(),
                *width_range.end(),
                LINE_STEP_M,
                METRES,
            ),
        ),
        (
            "/markings/hotLaneM",
            "Hot pit lane width (0 = no line)",
            slider(*lane_range.start(), *lane_range.end(), HALF_METRE, METRES),
        ),
        (
            "/markings/secondaryLaneM",
            "Secondary lane width (0 = no line)",
            slider(*lane_range.start(), *lane_range.end(), HALF_METRE, METRES),
        ),
    ]
}

/// The whole lane's settings, in card order.
fn lane_table() -> Vec<Row> {
    place_rows()
        .into_iter()
        .chain(box_rows())
        .chain(marking_rows())
        .collect()
}

/// The save paths of one merge's attributes, in the order the inspector shows them.
struct MergePaths {
    /// Which edge of the track it joins.
    side: &'static str,
    /// Road width.
    width: &'static str,
    /// Taper along the track edge.
    taper: &'static str,
    /// Flare at the merge.
    flare: &'static str,
    /// Angle off the track edge.
    leave: &'static str,
    /// Taper into the pit area.
    area: &'static str,
    /// Offset of the road's join across the pit area.
    offset: &'static str,
    /// Height over the track where the road crosses it (T-086).
    clearance: &'static str,
}

/// The entry merge's paths.
const ENTRY_PATHS: MergePaths = MergePaths {
    side: "/entry/at/side",
    width: "/entry/widthM",
    taper: "/entry/taperM",
    flare: "/entry/flareM",
    leave: "/entry/leaveDeg",
    area: "/entry/areaTaperM",
    offset: "/entry/areaOffsetM",
    clearance: "/entry/clearanceM",
};

/// The exit merge's paths.
const EXIT_PATHS: MergePaths = MergePaths {
    side: "/exit/at/side",
    width: "/exit/widthM",
    taper: "/exit/taperM",
    flare: "/exit/flareM",
    leave: "/exit/leaveDeg",
    area: "/exit/areaTaperM",
    offset: "/exit/areaOffsetM",
    clearance: "/exit/clearanceM",
};

/// One merge's attributes: `(path, label, control)`.
fn merge_table(end: PitEnd) -> Vec<Row> {
    let p = match end {
        PitEnd::Entry => ENTRY_PATHS,
        PitEnd::Exit => EXIT_PATHS,
    };
    let distance = slider(0.0, MERGE_SLIDER_MAX_M, WHOLE, METRES);
    let (leave, area) = (&LEAVE_RANGE_DEG, &AREA_TAPER_RANGE_M);
    let (offset, clearance) = (&AREA_OFFSET_RANGE_M, &CLEARANCE_RANGE_M);
    vec![
        (p.side, "Joins the track on", Control::Choice(SIDES)),
        (
            p.width,
            "Road width (entry/exit road)",
            slider(MIN_WIDTH_M, MAX_WIDTH_M, HALF_METRE, METRES),
        ),
        (p.taper, "Taper along the edge", distance),
        (p.flare, "Opens out over (flare)", distance),
        (
            p.leave,
            "Leave angle off the track",
            slider(*leave.start(), *leave.end(), WHOLE, DEGREES),
        ),
        (
            p.area,
            "Taper into the pit area",
            slider(*area.start(), MERGE_SLIDER_MAX_M, WHOLE, METRES),
        ),
        (
            p.offset,
            "Offset in the pit area (+ left)",
            slider(*offset.start(), *offset.end(), HALF_METRE, METRES),
        ),
        (
            p.clearance,
            "Height over the track (if it crosses)",
            slider(*clearance.start(), *clearance.end(), HALF_METRE, METRES),
        ),
    ]
    .into_iter()
    .chain(bridge::rows(end))
    .collect()
}

/// The settings of `group` with their values from `spec`.
#[must_use]
pub fn pit_fields(spec: &PitLaneSpec, group: PitFieldGroup) -> Vec<FieldInfo> {
    let table = match group {
        PitFieldGroup::Lane => lane_table(),
        PitFieldGroup::Merge(end) => merge_table(end),
    };
    // Values come from the save form, so paths and values always match what set_pit_setting takes.
    let mut form = serde_json::to_value(spec).unwrap_or(Value::Null);
    // The area width is not saved as one number: show the first element's.
    if let (Some(first), Some(map)) = (spec.elements.first(), form.as_object_mut()) {
        map.insert(
            BODY_WIDTH_SETTING.trim_start_matches('/').to_owned(),
            Value::from(first.spec.width_m()),
        );
    }
    table
        .into_iter()
        .map(|(name, label, control)| FieldInfo {
            name,
            label,
            control,
            value: form.pointer(name).cloned().unwrap_or(Value::Null),
        })
        .collect()
}

#[cfg(test)]
mod tests;
