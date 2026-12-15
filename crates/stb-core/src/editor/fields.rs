//! The editable attributes of each element kind (TRK-2 to TRK-5), in the order the
//! editor shows them (PREF-7), with labels and limits. The UI builds its controls
//! from these, so no limit or label is hard-coded on the Godot side. Field names are
//! the save names that [`Document::set_field`](super::Document::set_field) takes.

use serde_json::Value;

use crate::layout::{
    ElementSpec, MAX_TURN_DEG, MAX_WIDTH_M, MIN_WIDTH_M, effective_length_m, length_range_m,
};

/// Slider step for widths, metres.
const WIDTH_STEP_M: f64 = 0.5;
/// Slider step for lengths, metres.
const LENGTH_STEP_M: f64 = 1.0;
/// Slider step for degrees of turn.
const TURN_STEP_DEG: f64 = 1.0;
/// Slider step for the 0..1 and -1..1 shape sliders.
const SHAPE_STEP: f64 = 0.01;
/// Unit shown after metres.
const METRES: &str = "m";
/// Unit shown after degrees.
const DEGREES: &str = "°";
/// The optional length field, which reads as its effective length when unset.
pub const LENGTH_FIELD: &str = "lengthM";

/// How a field is edited.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Control {
    /// Pick one of `(save value, label)`.
    Choice(&'static [(&'static str, &'static str)]),
    /// A number slider. `ends` labels the two ends, when the number has no unit.
    Slider {
        /// Lowest value.
        min: f64,
        /// Highest value.
        max: f64,
        /// Step.
        step: f64,
        /// Unit after the number, or empty.
        unit: &'static str,
        /// Words for the low and high ends, or empty.
        ends: (&'static str, &'static str),
    },
}

/// One editable attribute of an element, with its current value.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldInfo {
    /// Save name, passed back to `set_field`.
    pub name: &'static str,
    /// Label for the UI.
    pub label: &'static str,
    /// How it is edited.
    pub control: Control,
    /// Its value now: a string for choices, a number for sliders.
    pub value: Value,
}

/// A fixed slider with no unit, labelled at both ends.
const fn spectrum(min: f64, ends: (&'static str, &'static str)) -> Control {
    Control::Slider {
        min,
        max: 1.0,
        step: SHAPE_STEP,
        unit: "",
        ends,
    }
}

/// The width slider (TRK-2).
const WIDTH: (&str, &str, Control) = (
    "widthM",
    "Width",
    Control::Slider {
        min: MIN_WIDTH_M,
        max: MAX_WIDTH_M,
        step: WIDTH_STEP_M,
        unit: METRES,
        ends: ("", ""),
    },
);

/// A corner's fields (TRK-4).
const CORNER: [(&str, &str, Control); 7] = [
    (
        "direction",
        "Direction",
        Control::Choice(&[("left", "Left"), ("right", "Right")]),
    ),
    (
        "apexType",
        "Apex",
        Control::Choice(&[("single", "Single"), ("multi", "Double")]),
    ),
    (
        "turnDeg",
        "Degrees",
        Control::Slider {
            min: 0.0,
            max: MAX_TURN_DEG,
            step: TURN_STEP_DEG,
            unit: DEGREES,
            ends: ("", ""),
        },
    ),
    ("tightness", "Radius", spectrum(0.0, ("Fast", "Hairpin"))),
    (
        "radiusChange",
        "Radius change",
        spectrum(-1.0, ("Decreasing", "Increasing")),
    ),
    WIDTH,
    (
        "widthChange",
        "Width change",
        spectrum(-1.0, ("Narrows", "Widens")),
    ),
];

/// A chicane's fields, before its length (TRK-5).
const CHICANE: [(&str, &str, Control); 3] = [
    (
        "direction",
        "Direction",
        Control::Choice(&[("left-right", "Left-right"), ("right-left", "Right-left")]),
    ),
    (
        "restriction",
        "Restriction",
        spectrum(0.0, ("Open", "Tight")),
    ),
    WIDTH,
];

/// The length slider for `element`, whose range depends on its other settings (TRK-3).
fn length_control(element: &ElementSpec) -> (&'static str, &'static str, Control) {
    let (min, max) = length_range_m(element);
    (
        LENGTH_FIELD,
        "Length",
        Control::Slider {
            min,
            max,
            step: LENGTH_STEP_M,
            unit: METRES,
            ends: ("", ""),
        },
    )
}

/// Every field of `element` with its value, in editor order.
#[must_use]
pub fn fields_of(element: &ElementSpec) -> Vec<FieldInfo> {
    let table: Vec<(&str, &str, Control)> = match element {
        ElementSpec::Straight(_) => vec![WIDTH, length_control(element)],
        ElementSpec::Corner(_) => CORNER.to_vec(),
        ElementSpec::Chicane(_) => CHICANE
            .into_iter()
            .chain([length_control(element)])
            .collect(),
    };
    // Values come from the save form, so names and values always match what set_field takes.
    let saved = serde_json::to_value(element).unwrap_or(Value::Null);
    table
        .into_iter()
        .map(|(name, label, control)| {
            let value = if name == LENGTH_FIELD {
                Value::from(effective_length_m(element))
            } else {
                saved.get(name).cloned().unwrap_or(Value::Null)
            };
            FieldInfo {
                name,
                label,
                control,
                value,
            }
        })
        .collect()
}

/// True when the element's length follows its other settings (always for corners).
#[must_use]
pub fn length_is_auto(element: &ElementSpec) -> bool {
    match element {
        ElementSpec::Straight(s) => s.length_m.is_none(),
        ElementSpec::Chicane(c) => c.length_m.is_none(),
        ElementSpec::Corner(_) => true,
    }
}

#[cfg(test)]
mod tests;
