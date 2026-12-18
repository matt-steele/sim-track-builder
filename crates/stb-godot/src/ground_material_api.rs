//! The ground material as seen from `GDScript` (T-216): the track's choice, the edit, and
//! the choices a picker lists. Like `lib.rs` this only converts types and runs inside
//! Godot, so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use crate::TrackSession;
use crate::glue::outcome;

/// Ground material queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The id of the track's ground material (`lawn`, `dry_dirt` or `scrub`).
    #[func]
    fn ground_material(&self) -> GString {
        GString::from(self.session.ground_material_id())
    }

    /// The track's ground as one key for the preview's texture cache and textures: the
    /// material id, then `#rrggbb` when a colour is picked.
    #[func]
    fn ground_look(&self) -> GString {
        GString::from(self.session.ground_look_key().as_str())
    }

    /// The colour the picker shows, as `rrggbb`: the picked one or the material's own.
    #[func]
    fn ground_colour(&self) -> GString {
        GString::from(self.session.ground_colour_shown().as_str())
    }

    /// Whether a ground colour is picked, rather than the material's own.
    #[func]
    fn ground_colour_is_picked(&self) -> bool {
        self.session.ground_colour_is_picked()
    }

    /// Picks the ground colour from `rrggbb` text; empty goes back to the material's own.
    /// Returns "" or the reason.
    #[func]
    fn set_ground_colour(&mut self, hex: GString) -> GString {
        outcome(self.session.set_ground_colour_hex(&hex.to_string()))
    }

    /// Sets the ground material by id. Returns "" or the reason.
    #[func]
    fn set_ground_material(&mut self, id: GString) -> GString {
        outcome(self.session.set_ground_material_id(&id.to_string()))
    }

    /// The choices a picker lists, as an array of `{id, label, needs_photo}` in picker order.
    #[func]
    fn ground_material_options() -> VarArray {
        let mut list = VarArray::new();
        for (id, label, needs_photo) in crate::session::Session::ground_material_options() {
            let mut entry = VarDictionary::new();
            entry.set("id", id);
            entry.set("label", label);
            entry.set("needs_photo", needs_photo);
            list.push(&entry.to_variant());
        }
        list
    }
}
