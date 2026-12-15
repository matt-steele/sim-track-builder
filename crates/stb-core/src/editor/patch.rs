//! Setting one field of an element by its save name (`widthM`, `turnDeg`, ...), so
//! the UI edits every attribute through one call. The element goes through its
//! save form, so a value is accepted exactly when a save with it would load.

use serde_json::Value;

use super::document::{Document, EditError};
use crate::layout::ElementSpec;

/// The tag field, which changes only through [`Document::change_kind`].
const KIND_FIELD: &str = "kind";

/// Sets an element's width, whatever its kind.
pub(super) fn set_width(element: &mut ElementSpec, width_m: f64) {
    match element {
        ElementSpec::Straight(s) => s.width_m = width_m,
        ElementSpec::Corner(c) => c.width_m = width_m,
        ElementSpec::Chicane(c) => c.width_m = width_m,
    }
}

/// `element` with field `name` set to `value`; `null` clears an optional field.
pub(super) fn patched(
    element: &ElementSpec,
    name: &str,
    value: Value,
) -> Result<ElementSpec, EditError> {
    let bad = |why: String| EditError::BadField(why);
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
        ElementSpec::Straight(_) | ElementSpec::Chicane(_) => Some("lengthM"),
        ElementSpec::Corner(_) => None,
    }
}

impl Document {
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
