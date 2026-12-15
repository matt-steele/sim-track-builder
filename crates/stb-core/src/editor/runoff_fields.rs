//! The editable attributes of a drivable area and of one of its boundary points
//! (ground model G 4/5), described like element fields so the Godot inspector
//! builds its controls from them and hard-codes no label or limit.

use serde_json::Value;

use super::fields::{Control, FieldInfo};
use crate::ground::{BoundaryPoint, MIN_OFFSET_M, RunoffArea};

/// Save name of an area's surface.
pub const SURFACE_FIELD: &str = "surface";
/// Name of an area's even width field: setting it puts every boundary point that far
/// out (T-021 verge bands); it shows the furthest point's distance.
pub const WIDTH_FIELD: &str = "evenWidthM";
/// Save name of a point's distance out from the road edge.
pub const OFFSET_FIELD: &str = "offsetM";
/// Save name of a point's height above its default.
pub const HEIGHT_OFFSET_FIELD: &str = "heightOffsetM";
/// Top of the out-from-edge slider, metres; larger values may be typed (up to
/// [`crate::ground::MAX_OFFSET_M`]).
const OFFSET_SLIDER_MAX_M: f64 = 100.0;
/// Step of the out-from-edge slider, metres.
pub const OFFSET_STEP_M: f64 = 0.5;
/// Reach of the height offset slider either way, metres. Far enough for a raised
/// verge or a sunken trap; the 3D preview's knobs reach the full limit.
const HEIGHT_SLIDER_M: f64 = 20.0;
/// Step of the height offset slider, metres.
const HEIGHT_STEP_M: f64 = 0.1;
/// Unit shown after metres.
const METRES: &str = "m";

/// The surface choices, as `(save name, label)`, in the editor's order.
const SURFACES: &[(&str, &str)] = &[
    ("asphalt", "Asphalt runoff"),
    ("gravel", "Gravel trap"),
    ("grass", "Grass"),
    ("sand", "Sand"),
];

/// The out-from-edge slider shared by an area's width and a point's distance out.
const OFFSET_SLIDER: Control = Control::Slider {
    min: MIN_OFFSET_M,
    max: OFFSET_SLIDER_MAX_M,
    step: OFFSET_STEP_M,
    unit: METRES,
    ends: ("", ""),
};

/// An area's fields: its surface, and its width (the furthest point out; setting it
/// gives every point that width).
#[must_use]
pub fn area_fields(area: &RunoffArea) -> Vec<FieldInfo> {
    let widest = area
        .points
        .iter()
        .map(|p| p.offset_m)
        .fold(MIN_OFFSET_M, f64::max);
    vec![
        FieldInfo {
            name: SURFACE_FIELD,
            label: "Surface",
            control: Control::Choice(SURFACES),
            value: Value::from(area.surface.name()),
        },
        FieldInfo {
            name: WIDTH_FIELD,
            label: "Width (every point)",
            control: OFFSET_SLIDER,
            value: Value::from(widest),
        },
    ]
}

/// A boundary point's fields: how far out it sits and its height offset.
#[must_use]
pub fn point_fields(point: &BoundaryPoint) -> Vec<FieldInfo> {
    vec![
        FieldInfo {
            name: OFFSET_FIELD,
            label: "Out from the edge",
            control: OFFSET_SLIDER,
            value: Value::from(point.offset_m),
        },
        FieldInfo {
            name: HEIGHT_OFFSET_FIELD,
            label: "Height offset",
            control: Control::Slider {
                min: -HEIGHT_SLIDER_M,
                max: HEIGHT_SLIDER_M,
                step: HEIGHT_STEP_M,
                unit: METRES,
                ends: ("", ""),
            },
            value: Value::from(point.height_offset_m),
        },
    ]
}

#[cfg(test)]
mod tests;
