//! The editable attributes of each element kind (TRK-2 to TRK-5), in the order the
//! editor shows them (PREF-7), with labels and limits. The UI builds its controls
//! from these, so no limit or label is hard-coded on the Godot side. Field names are
//! the save names that [`Document::set_field`](super::Document::set_field) takes.

use serde_json::Value;

use crate::layout::{
    CornerSpec, ElementSpec, MAX_TURN_DEG, MAX_WIDTH_M, MIN_WIDTH_M, TrackSpec,
    corner_radius_range, default_corner_radius, effective_length_m, length_range_m,
};

/// Slider step for widths, metres.
const WIDTH_STEP_M: f64 = 0.5;
/// Slider step for lengths, metres.
const LENGTH_STEP_M: f64 = 1.0;
/// Slider step for degrees of turn.
const TURN_STEP_DEG: f64 = 1.0;
/// Slider step for a corner's radius, metres.
const RADIUS_STEP_M: f64 = 0.5;
/// Slider step for the 0..1 and -1..1 shape sliders.
const SHAPE_STEP: f64 = 0.01;
/// Unit shown after metres.
const METRES: &str = "m";
/// Unit shown after degrees.
const DEGREES: &str = "°";
/// The layout field that sets every element's width (TRK-2).
pub const ALL_WIDTHS_FIELD: &str = "allWidthsM";
/// The layout field that turns the whole layout, degrees counter-clockwise (TRK-18).
pub const ROTATION_FIELD: &str = "rotationDeg";
/// Rotation slider limit either way, degrees.
const MAX_ROTATION_DEG: f64 = 180.0;
/// The optional length field, which reads as its effective length when unset.
pub const LENGTH_FIELD: &str = "lengthM";
/// A corner's radius in metres (U-04). It is not a save field: setting it sets the
/// saved `tightness` that gives that radius at the corner's width.
pub const RADIUS_FIELD: &str = "radiusM";

/// Fields whose slider covers the usual range but which may be typed larger: lengths,
/// the pit lane's gap, tapers and first box (T-039), which the pit lane checks, and
/// how far out an area's boundary point sits (ground model) and an area's even width
/// (T-021), which the area checks.
const OPEN_ENDED_FIELDS: [&str; 7] = [
    LENGTH_FIELD,
    "/anchor/gapM",
    "/entry/taperM",
    "/exit/taperM",
    "/boxes/firstM",
    super::runoff_fields::OFFSET_FIELD,
    super::runoff_fields::WIDTH_FIELD,
];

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

impl FieldInfo {
    /// True when a value past the slider's top may be typed: the length slider covers
    /// the usual range, but a straight or chicane may be as long as the track needs.
    #[must_use]
    pub fn open_ended(&self) -> bool {
        OPEN_ENDED_FIELDS.contains(&self.name)
    }

    /// True when the slider should move by ratio rather than evenly: a length spans
    /// from metres to a kilometre, so an even slider leaves its short half unusable (U-03).
    #[must_use]
    pub fn log_scale(&self) -> bool {
        self.name == LENGTH_FIELD
    }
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

/// A corner's fields up to its radius (TRK-4).
const CORNER_BEFORE_RADIUS: [(&str, &str, Control); 3] = [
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
];

/// A corner's fields after its radius.
const CORNER_AFTER_RADIUS: [(&str, &str, Control); 3] = [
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

/// A corner's radius slider in metres, from the tightest to the widest it can be at its
/// width (U-04). The slider's ends are the hairpin and the fast sweeper.
fn radius_control(corner: &CornerSpec) -> (&'static str, &'static str, Control) {
    let (min, max) = corner_radius_range(corner.width_m);
    (
        RADIUS_FIELD,
        "Radius",
        Control::Slider {
            min,
            max,
            step: RADIUS_STEP_M,
            unit: METRES,
            ends: ("Hairpin", "Fast"),
        },
    )
}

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
        ElementSpec::Corner(c) => CORNER_BEFORE_RADIUS
            .into_iter()
            .chain([radius_control(c)])
            .chain(CORNER_AFTER_RADIUS)
            .collect(),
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
            let value = match (name, element) {
                (LENGTH_FIELD, _) => Value::from(effective_length_m(element)),
                (RADIUS_FIELD, ElementSpec::Corner(c)) => Value::from(default_corner_radius(c)),
                _ => saved.get(name).cloned().unwrap_or(Value::Null),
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

/// The whole-layout settings: one width for every element, and the rotation.
/// Values are the first element's width and the rotation in degrees.
#[must_use]
pub fn layout_fields(track: &TrackSpec) -> Vec<FieldInfo> {
    let width = track.elements.first().map_or(0.0, ElementSpec::width_m);
    let rotation = Control::Slider {
        min: -MAX_ROTATION_DEG,
        max: MAX_ROTATION_DEG,
        step: TURN_STEP_DEG,
        unit: DEGREES,
        ends: ("", ""),
    };
    vec![
        FieldInfo {
            name: ALL_WIDTHS_FIELD,
            label: "All widths",
            control: WIDTH.2,
            value: Value::from(width),
        },
        FieldInfo {
            name: ROTATION_FIELD,
            label: "Rotation",
            control: rotation,
            value: Value::from(track.rotation_rad.unwrap_or(0.0).to_degrees()),
        },
    ]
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
