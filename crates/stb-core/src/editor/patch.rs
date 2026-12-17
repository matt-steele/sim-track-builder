//! Setting one field of an element by its save name (`widthM`, `turnDeg`, ...), so
//! the UI edits every attribute through one call. The element goes through its
//! save form, so a value is accepted exactly when a save with it would load.

use serde_json::Value;

use super::document::{Document, EditError};
use super::fields::RADIUS_FIELD;
use crate::layout::{
    ElementSpec, TrackSpec, clamp_width, default_corner_radius, default_length_m,
    tightness_for_radius,
};

/// The tag field, which changes only through [`Document::change_kind`].
const KIND_FIELD: &str = "kind";

/// Sets an element's width, whatever its kind.
pub(super) fn set_width(element: &mut ElementSpec, width_m: f64) {
    match element {
        ElementSpec::Straight(s) => s.width_m = width_m,
        ElementSpec::Corner(c) => c.width_m = width_m,
    }
}

/// Brings every element's width into the editor's range, as the road mesh already does, so a
/// file with a width just outside it (the legacy web app allowed some) opens with the road as
/// drawn instead of being refused. A width that is not a number stays, and the layout check
/// refuses it.
pub(super) fn clamp_widths(track: &mut TrackSpec) {
    for element in &mut track.elements {
        let width = element.width_m();
        if width.is_finite() {
            set_width(element, clamp_width(width));
        }
    }
}

/// Sets an element's width and keeps a corner's radius in metres: its tightness is
/// re-derived for the new width, so the road gets wider without the corner growing and
/// opening the loop (T-146). A straight's length is pinned too, so it does not follow the width. A radius the new width cannot reach goes to its nearest end.
pub(super) fn set_width_keeping_radius(element: &mut ElementSpec, width_m: f64) {
    // Step 1: the radius in metres before the change; a straight with no set length
    // keeps the length its old width gave it, as the default length follows the width.
    let radius = match element {
        ElementSpec::Corner(c) => Some(default_corner_radius(c)),
        ElementSpec::Straight(s) => {
            s.length_m = Some(
                s.length_m
                    .unwrap_or_else(|| default_length_m(&ElementSpec::Straight(s.clone()))),
            );
            None
        }
    };
    // Step 2: the new width.
    set_width(element, width_m);
    // Step 3: the tightness that gives the same radius at the new width.
    if let (ElementSpec::Corner(c), Some(radius)) = (element, radius) {
        c.tightness = tightness_for_radius(width_m, radius);
    }
}

/// The save field and value that set a corner's radius to `value` metres: its
/// `tightness`, for the corner's width. Other fields pass through unchanged.
fn saved_form(
    element: &ElementSpec,
    name: &str,
    value: Value,
) -> Result<(String, Value), EditError> {
    let (ElementSpec::Corner(corner), RADIUS_FIELD) = (element, name) else {
        return Ok((name.to_owned(), value));
    };
    let radius = value
        .as_f64()
        .ok_or_else(|| EditError::BadField("bad value for `radiusM`: not a number".to_owned()))?;
    Ok((
        "tightness".to_owned(),
        Value::from(tightness_for_radius(corner.width_m, radius)),
    ))
}

/// `element` with field `name` set to `value`; `null` clears an optional field. A
/// corner's `radiusM` sets its tightness.
pub(super) fn patched(
    element: &ElementSpec,
    name: &str,
    value: Value,
) -> Result<ElementSpec, EditError> {
    let bad = |why: String| EditError::BadField(why);
    let (name, value) = saved_form(element, name, value)?;
    let name = name.as_str();
    if name == KIND_FIELD {
        return Err(bad(
            "change the element type with its type control".to_owned()
        ));
    }
    // Only fields the element already has, or optional ones its kind declares, may be set.
    let Ok(Value::Object(mut fields)) = serde_json::to_value(element) else {
        return Err(bad("element could not be read".to_owned()));
    };
    let known = fields.contains_key(name) || optional_field(element) == Some(name);
    if !known {
        return Err(bad(format!("this element has no setting `{name}`")));
    }
    if value.is_null() {
        fields.remove(name);
    } else {
        fields.insert(name.to_owned(), value);
    }
    serde_json::from_value(Value::Object(fields))
        .map_err(|e| bad(format!("bad value for `{name}`: {e}")))
}

/// The optional field a kind may leave out of its save, if any.
fn optional_field(element: &ElementSpec) -> Option<&'static str> {
    match element {
        ElementSpec::Straight(_) => Some("lengthM"),
        ElementSpec::Corner(_) => None,
    }
}

impl Document {
    /// Sets every element to the same width (TRK-2). Corner radii stay the same in metres,
    /// so the layout keeps its shape and a closed loop stays closed (T-146).
    pub fn set_all_widths(&mut self, width_m: f64) {
        for element in &mut self.track.elements {
            set_width_keeping_radius(element, width_m);
        }
    }

    /// Sets one field of the element at `index` by its save name. `null` clears an
    /// optional field such as `lengthM`, going back to the default length.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`], or [`EditError::BadField`] for an unknown field or a wrong type.
    pub fn set_field(&mut self, index: usize, name: &str, value: Value) -> Result<(), EditError> {
        let next = patched(self.element(index)?, name, value)?;
        self.track.elements[index] = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
