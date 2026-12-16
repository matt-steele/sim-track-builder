//! Corner names as seen from `GDScript` (T-041): reading and setting an element's
//! name. Like `lib.rs` this only converts types and runs inside Godot, so the
//! `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use crate::TrackSession;
use crate::glue::{index, outcome};
use crate::session::Session;

/// Corner names for the element card.
#[godot_api(secondary)]
impl TrackSession {
    /// The name of element `at`, or an empty string when it has none.
    #[func]
    fn corner_name(&self, at: i64) -> GString {
        GString::from(&self.session.corner_name(index(at)))
    }

    /// Names element `at`; an empty name clears it. Returns an empty string, or
    /// the reason it was refused.
    #[func]
    fn set_corner_name(&mut self, at: i64, name: GString) -> GString {
        outcome(self.session.set_corner_name(index(at), &name.to_string()))
    }

    /// The most characters a name keeps.
    #[func]
    fn max_corner_name_chars() -> i64 {
        i64::try_from(Session::max_corner_name_chars()).unwrap_or(i64::MAX)
    }
}
