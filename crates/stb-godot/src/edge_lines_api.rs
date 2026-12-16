//! The white edge line setting as seen from `GDScript` (T-231). Like `lib.rs` this only
//! converts types and runs inside Godot, so the `GDScript` unit tests in `godot/tests/`
//! cover it.

use godot::prelude::*;

use crate::TrackSession;
use crate::glue::outcome;

/// Edge line query and edit.
#[godot_api(secondary)]
impl TrackSession {
    /// Whether the track has a white edge line along both road edges.
    #[func]
    fn edge_lines(&self) -> bool {
        self.session.edge_lines()
    }

    /// Turns the white edge line on or off. Returns "" or the reason.
    #[func]
    fn set_edge_lines(&mut self, on: bool) -> GString {
        outcome(self.session.set_edge_lines(on))
    }
}
