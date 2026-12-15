//! The start/finish and the driving direction as seen from `GDScript` (T-073): choosing
//! the start straight, dragging its start line, the line and grid slots to draw, and
//! reversing the direction, and auto-closing an open layout (T-014). Like `lib.rs` this only
//! converts types and runs inside Godot, so the `GDScript` unit tests in `godot/tests/`
//! cover it.

use godot::prelude::*;

use crate::TrackSession;
use crate::glue::{index, outcome, to_gd_index};
use crate::session::{SlotView, StartView};

/// A map pair as a Godot vector.
fn vector(p: [f32; 2]) -> Vector2 {
    Vector2::new(p[0], p[1])
}

/// One grid slot as `{at, forward}`.
fn slot_dict(slot: &SlotView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("at", vector(slot.at));
    d.set("forward", vector(slot.forward));
    d
}

/// The start/finish as `{left, right, forward, grid_slots, pit_boxes, full_slots,
/// full_grid_m, chosen, slots}`.
fn start_dict(view: &StartView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("left", vector(view.line[0]));
    d.set("right", vector(view.line[1]));
    d.set("forward", vector(view.forward));
    d.set("grid_slots", view.grid_slots as i64);
    d.set("pit_boxes", view.pit_boxes as i64);
    d.set("full_slots", view.full_slots as i64);
    d.set("full_grid_m", view.full_grid_m);
    d.set("chosen", view.chosen);
    let mut slots = VarArray::new();
    for slot in &view.slots {
        slots.push(&slot_dict(slot).to_variant());
    }
    d.set("slots", &slots);
    d
}

/// Start/finish and direction queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// Index of the chosen start/finish straight, or -1 for automatic placement.
    #[func]
    fn start_element(&self) -> i64 {
        to_gd_index(self.session.start_element())
    }

    /// Chooses the straight at `at` as the start/finish, or automatic with -1.
    /// Returns an empty string, or the reason it was refused.
    #[func]
    fn set_start_element(&mut self, at: i64) -> GString {
        let choice = (at >= 0).then(|| index(at));
        outcome(self.session.set_start_element(choice))
    }

    /// Moves the start line to the point on the chosen straight nearest map position `at`.
    #[func]
    fn drag_start_line(&mut self, at: Vector2) -> GString {
        outcome(
            self.session
                .drag_start_line([f64::from(at.x), f64::from(at.y)]),
        )
    }

    /// The start/finish to draw (see `start_dict`), or an empty dictionary when there is none.
    #[func]
    fn start_view(&self) -> VarDictionary {
        self.session
            .start_view()
            .map_or_else(VarDictionary::new, |v| start_dict(&v))
    }

    /// Reverses the driving direction. Returns an empty string, or the reason it was refused.
    #[func]
    fn reverse_direction(&mut self) -> GString {
        outcome(self.session.reverse_direction())
    }

    /// True when the layout is open, so auto-close has something to do.
    #[func]
    fn can_auto_close(&self) -> bool {
        self.session.can_auto_close()
    }

    /// Closes an open layout, adding a corner, a straight and a corner to join its ends
    /// when needed. Returns an empty string, or the reason it was refused.
    #[func]
    fn auto_close(&mut self) -> GString {
        outcome(self.session.auto_close())
    }
}
