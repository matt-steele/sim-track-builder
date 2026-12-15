//! The editable attributes of each element type (TRK-2 to TRK-5), with their
//! limits, so the UI builds its controls from the core instead of hard-coding them.

use stb_core::layout::{
    ApexType, ChicaneDirection, ElementSpec, MAX_TURN_DEG, MAX_WIDTH_M, MIN_WIDTH_M, TurnDirection,
    effective_length_m, length_range_m,
};

/// Slider step for widths, metres.
const WIDTH_STEP_M: f64 = 0.5;
/// Slider step for lengths, metres.
const LENGTH_STEP_M: f64 = 1.0;
/// Slider step for degrees of turn.
const TURN_STEP_DEG: f64 = 1.0;
/// Slider step for the 0..1 and -1..1 shape sliders.
const SHAPE_STEP: f64 = 0.01;

/// One editable attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// Which way it turns: 0 left (left-right for chicanes), 1 right (right-left).
    Direction,
    /// 0 single apex, 1 double.
    Apex,
    /// Degrees of turn.
    TurnDeg,
    /// 0 fast sweeper to 1 hairpin; sets the radius.
    Tightness,
    /// -1 tightens to 1 opens up.
    RadiusChange,
    /// Track width, metres.
    Width,
    /// -1 narrows to 1 widens.
    WidthChange,
    /// 0 open to 1 tight.
    Restriction,
    /// Length, metres (straights and chicanes).
    Length,
}

/// A field's current value and slider limits, for the UI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldView {
    /// Which field.
    pub field: Field,
    /// Its value now.
    pub value: f64,
    /// Lowest value.
    pub min: f64,
    /// Highest value.
    pub max: f64,
    /// Slider step.
    pub step: f64,
}

impl Field {
    /// Every field, for name lookups.
    const ALL: [Self; 9] = [
        Self::Direction,
        Self::Apex,
        Self::TurnDeg,
        Self::Tightness,
        Self::RadiusChange,
        Self::Width,
        Self::WidthChange,
        Self::Restriction,
        Self::Length,
    ];

    /// The name the UI uses.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Direction => "direction",
            Self::Apex => "apex",
            Self::TurnDeg => "turn_deg",
            Self::Tightness => "tightness",
            Self::RadiusChange => "radius_change",
            Self::Width => "width",
            Self::WidthChange => "width_change",
            Self::Restriction => "restriction",
            Self::Length => "length",
        }
    }

    /// The field with a UI name.
    ///
    /// # Errors
    /// A message for an unknown name.
    pub fn from_name(name: &str) -> Result<Self, String> {
        Self::ALL
            .into_iter()
            .find(|f| f.name() == name)
            .ok_or_else(|| format!("unknown field {name}"))
    }

    /// `(min, max, step)` for this field on `element`.
    #[must_use]
    pub fn limits(self, element: &ElementSpec) -> (f64, f64, f64) {
        match self {
            Self::Direction | Self::Apex => (0.0, 1.0, 1.0),
            Self::TurnDeg => (0.0, MAX_TURN_DEG, TURN_STEP_DEG),
            Self::Tightness | Self::Restriction => (0.0, 1.0, SHAPE_STEP),
            Self::RadiusChange | Self::WidthChange => (-1.0, 1.0, SHAPE_STEP),
            Self::Width => (MIN_WIDTH_M, MAX_WIDTH_M, WIDTH_STEP_M),
            Self::Length => {
                let (min, max) = length_range_m(element);
                (min, max, LENGTH_STEP_M)
            }
        }
    }
}

/// The fields an element has, in the fixed order the editor shows them (PREF-7).
#[must_use]
pub fn fields_of(element: &ElementSpec) -> &'static [Field] {
    match element {
        ElementSpec::Straight(_) => &[Field::Width, Field::Length],
        ElementSpec::Corner(_) => &[
            Field::Direction,
            Field::Apex,
            Field::TurnDeg,
            Field::Tightness,
            Field::RadiusChange,
            Field::Width,
            Field::WidthChange,
        ],
        ElementSpec::Chicane(_) => &[
            Field::Direction,
            Field::Restriction,
            Field::Width,
            Field::Length,
        ],
    }
}

/// 0 or 1 for a two-way choice.
fn flag(second: bool) -> f64 {
    if second { 1.0 } else { 0.0 }
}

/// A field's value on `element`, or `None` if the element has no such field.
#[must_use]
pub fn get(element: &ElementSpec, field: Field) -> Option<f64> {
    if !fields_of(element).contains(&field) {
        return None;
    }
    Some(match (element, field) {
        (_, Field::Width) => element.width_m(),
        (_, Field::Length) => effective_length_m(element),
        (ElementSpec::Corner(c), Field::Direction) => flag(c.direction == TurnDirection::Right),
        (ElementSpec::Corner(c), Field::Apex) => flag(c.apex_type == ApexType::Multi),
        (ElementSpec::Corner(c), Field::TurnDeg) => c.turn_deg,
        (ElementSpec::Corner(c), Field::Tightness) => c.tightness,
        (ElementSpec::Corner(c), Field::RadiusChange) => c.radius_change,
        (ElementSpec::Corner(c), Field::WidthChange) => c.width_change,
        (ElementSpec::Chicane(c), Field::Direction) => {
            flag(c.direction == ChicaneDirection::RightLeft)
        }
        (ElementSpec::Chicane(c), _) => c.restriction,
        // fields_of has already ruled out every other pairing.
        _ => unreachable!("field {field:?} checked against fields_of"),
    })
}

/// Every field of `element` with its value and limits, in editor order.
#[must_use]
pub fn views(element: &ElementSpec) -> Vec<FieldView> {
    fields_of(element)
        .iter()
        .filter_map(|&field| {
            let (min, max, step) = field.limits(element);
            get(element, field).map(|value| FieldView {
                field,
                value,
                min,
                max,
                step,
            })
        })
        .collect()
}

/// Sets a field, clamped to its limits; two-way choices pick the second option above 0.5.
///
/// # Errors
/// A message if the value is not a number or the element has no such field.
pub fn set(element: &mut ElementSpec, field: Field, value: f64) -> Result<(), String> {
    if !value.is_finite() {
        return Err(format!("{} must be a number", field.name()));
    }
    if !fields_of(element).contains(&field) {
        return Err(format!("this element has no {}", field.name()));
    }
    let (min, max, _) = field.limits(element);
    let v = value.clamp(min, max);
    let second = v > 0.5;
    match (element, field) {
        (ElementSpec::Straight(s), Field::Width) => s.width_m = v,
        (ElementSpec::Straight(s), _) => s.length_m = Some(v),
        (ElementSpec::Corner(c), Field::Width) => c.width_m = v,
        (ElementSpec::Corner(c), Field::Direction) => {
            c.direction = if second {
                TurnDirection::Right
            } else {
                TurnDirection::Left
            };
        }
        (ElementSpec::Corner(c), Field::Apex) => {
            c.apex_type = if second {
                ApexType::Multi
            } else {
                ApexType::Single
            };
        }
        (ElementSpec::Corner(c), Field::TurnDeg) => c.turn_deg = v,
        (ElementSpec::Corner(c), Field::Tightness) => c.tightness = v,
        (ElementSpec::Corner(c), Field::RadiusChange) => c.radius_change = v,
        (ElementSpec::Corner(c), _) => c.width_change = v,
        (ElementSpec::Chicane(c), Field::Width) => c.width_m = v,
        (ElementSpec::Chicane(c), Field::Length) => c.length_m = Some(v),
        (ElementSpec::Chicane(c), Field::Direction) => {
            c.direction = if second {
                ChicaneDirection::RightLeft
            } else {
                ChicaneDirection::LeftRight
            };
        }
        (ElementSpec::Chicane(c), _) => c.restriction = v,
    }
    Ok(())
}

/// Returns a straight's or chicane's length to automatic (TRK-3). Corners have no set length.
pub fn reset_length(element: &mut ElementSpec) {
    match element {
        ElementSpec::Straight(s) => s.length_m = None,
        ElementSpec::Chicane(c) => c.length_m = None,
        ElementSpec::Corner(_) => {}
    }
}

/// True when the element's length is automatic (always true for corners).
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
