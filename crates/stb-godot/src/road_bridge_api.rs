//! The road bridge settings as seen from `GDScript` (T-220). Like `lib.rs` this only
//! converts types and runs inside Godot, so the `GDScript` unit tests in `godot/tests/`
//! cover it.

use godot::prelude::*;

use crate::TrackSession;
use crate::glue::{field_list, outcome, to_json};

/// Road bridge query and edit.
#[godot_api(secondary)]
impl TrackSession {
    /// The settings of the bridge built where the road passes over itself, as field
    /// dictionaries (see `field_row.gd`); each field's `name` is its save name.
    #[func]
    fn road_bridge_fields(&self) -> VarArray {
        field_list(&self.session.road_bridge_fields())
    }

    /// Sets the road bridge setting `name` (a `name` from `road_bridge_fields`).
    /// Returns "" or the reason.
    #[func]
    fn set_road_bridge_field(&mut self, name: GString, value: Variant) -> GString {
        let result =
            to_json(&value).and_then(|v| self.session.set_road_bridge_field(&name.to_string(), &v));
        outcome(result)
    }
}
