//! AC's track id rule as seen from `GDScript` (T-069): the default id, what is wrong
//! with a typed id, and the nearest id that follows the rule. The rule itself is
//! `stb_core::naming`, which the exporter also enforces, so the Export card and the
//! export always agree. Like `lib.rs` this only converts types and runs inside
//! Godot, so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;
use stb_core::naming::{DEFAULT_TRACK_ID, TRACK_ID};

use crate::TrackSession;

/// Track id queries for the Export card.
#[godot_api(secondary)]
impl TrackSession {
    /// The track id a new export starts with.
    #[func]
    fn default_track_id() -> GString {
        GString::from(DEFAULT_TRACK_ID)
    }

    /// Why `id` cannot be a track id, with the id to use instead, or an empty
    /// string when it follows the rule.
    #[func]
    fn track_id_problem(id: GString) -> GString {
        match TRACK_ID.check(&id.to_string()) {
            Ok(()) => GString::new(),
            Err(e) => GString::from(&e.to_string()),
        }
    }

    /// The nearest track id to `raw` that follows the rule (`raw` itself when it does).
    #[func]
    fn suggest_track_id(raw: GString) -> GString {
        GString::from(&TRACK_ID.suggest(&raw.to_string()))
    }
}
