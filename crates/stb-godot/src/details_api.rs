//! The track's picker details as seen from `GDScript` (B-09): the field list for the
//! Export settings' "Track details" group, and setting one. Like `lib.rs` this only
//! converts types and runs inside Godot, so the `GDScript` unit tests in `godot/tests/`
//! cover it.

use godot::prelude::*;

use crate::TrackSession;
use crate::glue::outcome;

/// Track details for the Export settings.
#[godot_api(secondary)]
impl TrackSession {
    /// Every detail as `{name, label, hint, multiline, value}`, in display order.
    #[func]
    fn track_details(&self) -> VarArray {
        let mut list = VarArray::new();
        for row in self.session.track_detail_rows() {
            let mut d = VarDictionary::new();
            d.set("name", row.name);
            d.set("label", row.label);
            d.set("hint", row.hint);
            d.set("multiline", row.multiline);
            d.set("value", &GString::from(&row.value));
            list.push(&d.to_variant());
        }
        list
    }

    /// Sets the detail `name` (a `name` from `track_details`) to `text`. Returns an
    /// empty string, or the reason it was refused.
    #[func]
    fn set_track_detail(&mut self, name: GString, text: GString) -> GString {
        outcome(
            self.session
                .set_track_detail(&name.to_string(), &text.to_string()),
        )
    }
}
