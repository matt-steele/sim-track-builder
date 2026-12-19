//! The racing line as seen from `GDScript` (LINE-1 to LINE-5): the line and its points to
//! draw, picking a point, and the line tools' edits. Like `lib.rs` this only converts types
//! and runs inside Godot, so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

// Kept at the crate root so coverage.sh exempts it by its `_api.rs` name.
#[path = "camera_path_api.rs"]
mod camera_path_api;

use crate::TrackSession;
use crate::glue::{outcome, points};
use crate::session::{HandleView, Session};

/// A map position from Godot as the session's `[x, y]`.
fn map(at: Vector2) -> [f64; 2] {
    [f64::from(at.x), f64::from(at.y)]
}

/// One racing line point as `{id, kind, at, edited, added}`.
fn handle_dict(h: &HandleView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&h.id));
    d.set("kind", &GString::from(h.kind));
    d.set("at", Vector2::new(h.at[0], h.at[1]));
    d.set("edited", h.edited);
    d.set("added", h.added);
    d
}

/// Racing line queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The kinds of point the user can add, in chooser order.
    #[func]
    fn line_kind_names() -> PackedStringArray {
        Session::line_kind_names()
            .into_iter()
            .map(GString::from)
            .collect()
    }

    /// The eye height the driver's camera starts with, metres above the road.
    #[func]
    fn drive_eye_height() -> f64 {
        Session::drive_eye_height()
    }

    /// The camera routes this track offers, in menu order, each `{id, label}`.
    #[func]
    fn camera_path_kinds(&self) -> VarArray {
        let mut list = VarArray::new();
        for (id, label) in self.session.camera_path_kinds() {
            let mut d = VarDictionary::new();
            d.set("id", &GString::from(id));
            d.set("label", &GString::from(label));
            list.push(&d.to_variant());
        }
        list
    }

    /// Map points along the racing line, start to finish.
    #[func]
    fn line_points(&self) -> PackedVector2Array {
        points(self.session.line_points())
    }

    /// The racing line's points on the track; see `handle_dict` for each entry's keys.
    #[func]
    fn line_handles(&self) -> VarArray {
        let mut list = VarArray::new();
        for h in self.session.line_handles() {
            list.push(&handle_dict(&h).to_variant());
        }
        list
    }

    /// The id of the point nearest map position `at` within `radius_m` metres, or empty.
    #[func]
    fn line_handle_at(&self, at: Vector2, radius_m: f64) -> GString {
        GString::from(
            &self
                .session
                .line_handle_at(map(at), radius_m)
                .unwrap_or_default(),
        )
    }

    /// Adds a point of `kind` where a tap at `at` lands (snapping to the line within `snap_m`).
    /// Returns `{id, error}`: the new point's id on success, else an empty id and the reason.
    #[func]
    fn add_line_point(&mut self, at: Vector2, snap_m: f64, kind: GString) -> VarDictionary {
        let (id, error) = match self
            .session
            .add_line_point(map(at), snap_m, &kind.to_string())
        {
            Ok(id) => (id, String::new()),
            Err(error) => (String::new(), error),
        };
        let mut d = VarDictionary::new();
        d.set("id", &GString::from(&id));
        d.set("error", &GString::from(&error));
        d
    }

    /// Drags point `id` to map position `at`; one drag is one undo step.
    #[func]
    fn move_line_point(&mut self, id: GString, at: Vector2) -> GString {
        outcome(self.session.move_line_point(&id.to_string(), map(at)))
    }

    /// Removes point `id` (a default point stays hidden until reset or undo).
    #[func]
    fn remove_line_point(&mut self, id: GString) -> GString {
        outcome(self.session.remove_line_point(&id.to_string()))
    }

    /// Puts the racing line back to the default line.
    #[func]
    fn reset_line(&mut self) -> GString {
        outcome(self.session.reset_line())
    }

    /// True when the racing line has been edited.
    #[func]
    fn line_edited(&self) -> bool {
        self.session.line_edited()
    }
}
