//! The start/finish and the driving direction as seen from `GDScript` (T-073): choosing
//! the start straight, dragging its start line, the line, grid slots and pit boxes to
//! draw, the grid and pit box design (T-023), reversing the direction, and auto-closing
//! an open layout (T-014). Like `lib.rs` this only converts types and runs inside Godot,
//! so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use crate::TrackSession;
use crate::glue::{field_list, index, outcome, to_gd_index, to_json};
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

/// A list of slots or boxes as an array of `{at, forward}`.
fn slot_list(list: &[SlotView]) -> VarArray {
    let mut out = VarArray::new();
    for slot in list {
        out.push(&slot_dict(slot).to_variant());
    }
    out
}

/// A pair of metres narrowed to the single precision the map draws in.
fn narrow(pair: [f64; 2]) -> [f32; 2] {
    pair.map(|m| m as f32)
}

/// The start/finish as `{left, right, forward, grid_slots, pit_boxes, full_slots,
/// full_grid_m, chosen, slots, boxes, slot_size, box_size}`, plus `finish_left`, `finish_right` and
/// `finish_forward` on a point-to-point track, whose finish line is separate.
fn start_dict(view: &StartView) -> VarDictionary {
    // Step 1: the start line, grid and boxes.
    let mut d = VarDictionary::new();
    d.set("left", vector(view.line[0]));
    d.set("right", vector(view.line[1]));
    d.set("forward", vector(view.forward));
    d.set("grid_slots", view.grid_slots as i64);
    d.set("pit_boxes", view.pit_boxes as i64);
    d.set("full_slots", view.full_slots as i64);
    d.set("full_grid_m", view.full_grid_m);
    d.set("chosen", view.chosen);
    d.set("slots", &slot_list(&view.slots));
    d.set("boxes", &slot_list(&view.boxes));
    // Sizes of a slot and of a pit box, as `[length, width]` metres (T-281).
    d.set("slot_size", vector(narrow(view.slot_size)));
    d.set("box_size", vector(narrow(view.box_size)));
    // Step 2: a point-to-point track's separate finish line.
    if let Some(finish) = view.finish {
        d.set("finish_left", vector(finish.ends[0]));
        d.set("finish_right", vector(finish.ends[1]));
        d.set("finish_forward", vector(finish.forward));
    }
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

    /// Whether element `at` is part of the chosen start/finish straight (a run of
    /// consecutive straights the start line slides along).
    #[func]
    fn in_start_run(&self, at: i64) -> bool {
        at >= 0 && self.session.in_start_run(index(at))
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

    /// Marks the layout point-to-point (an A-to-B track with separate start and finish
    /// lines, T-071) or back to a lap layout. Returns an empty string, or the reason it
    /// was refused.
    #[func]
    fn set_point_to_point(&mut self, on: bool) -> GString {
        outcome(self.session.set_point_to_point(on))
    }

    /// True when the layout is a point-to-point (A-to-B) track.
    #[func]
    fn is_point_to_point(&self) -> bool {
        self.session.is_point_to_point()
    }

    /// Why this point-to-point track cannot be exported yet, or an empty string.
    #[func]
    fn point_to_point_problem(&self) -> GString {
        GString::from(self.session.point_to_point_problem())
    }

    /// The start/finish to draw (see `start_dict`), or an empty dictionary when there is none.
    #[func]
    fn start_view(&self) -> VarDictionary {
        self.session
            .start_view()
            .map_or_else(VarDictionary::new, |v| start_dict(&v))
    }

    /// The grid design's `group` settings (`grid` or `pits`); each field's `name` is its save name.
    #[func]
    fn grid_settings(&self, group: GString) -> VarArray {
        field_list(&self.session.grid_settings(&group.to_string()))
    }

    /// Sets the grid setting `name` (a `name` from `grid_settings`). Returns an empty
    /// string, or the reason it was refused.
    #[func]
    fn set_grid_setting(&mut self, name: GString, value: Variant) -> GString {
        let result =
            to_json(&value).and_then(|v| self.session.set_grid_setting(&name.to_string(), v));
        outcome(result)
    }

    /// A warning about the pit lane being far from the chosen start line (B-08), or an
    /// empty string when there is nothing to warn about. Distances are in metres.
    #[func]
    fn pit_start_warning(&self) -> GString {
        GString::from(&self.session.pit_start_warning().unwrap_or_default())
    }

    /// Moves the pit lane along the track to the chosen start line. Returns an empty
    /// string, or the reason it was refused.
    #[func]
    fn move_pit_to_start(&mut self) -> GString {
        outcome(self.session.move_pit_to_start())
    }

    /// Moves grid slot or pit box `index` of `kind` (`slot` or `box`) to map position `at`.
    /// Returns an empty string, or the reason it was refused.
    #[func]
    fn move_grid_marker(&mut self, kind: GString, index: i64, at: Vector2) -> GString {
        let at = [f64::from(at.x), f64::from(at.y)];
        outcome(
            self.session
                .move_grid_marker(&kind.to_string(), crate::glue::index(index), at),
        )
    }

    /// Adds a grid slot or pit box of `kind` at map position `at`.
    /// Returns an empty string, or the reason it was refused.
    #[func]
    fn add_grid_marker(&mut self, kind: GString, at: Vector2) -> GString {
        let at = [f64::from(at.x), f64::from(at.y)];
        outcome(self.session.add_grid_marker(&kind.to_string(), at))
    }

    /// Removes grid slot or pit box `index` of `kind`; the later ones move up a number.
    /// Returns an empty string, or the reason it was refused.
    #[func]
    fn remove_grid_marker(&mut self, kind: GString, index: i64) -> GString {
        outcome(
            self.session
                .remove_grid_marker(&kind.to_string(), crate::glue::index(index)),
        )
    }

    /// Puts grid slot or pit box `index` of `kind` back where the design places it.
    /// Returns an empty string, or the reason it was refused.
    #[func]
    fn reset_grid_marker(&mut self, kind: GString, index: i64) -> GString {
        outcome(
            self.session
                .reset_grid_marker(&kind.to_string(), crate::glue::index(index)),
        )
    }

    /// True when a pit lane holds the boxes, so the pit box settings do not apply.
    #[func]
    fn grid_pits_on_lane(&self) -> bool {
        self.session.grid_pits_on_lane()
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
    /// when needed. Returns `{error, notice}`: `error` is empty on success, otherwise
    /// the reason it was refused; `notice` says what was added.
    #[func]
    fn auto_close(&mut self) -> VarDictionary {
        let mut d = VarDictionary::new();
        let (error, notice) = match self.session.auto_close() {
            Ok(notice) => (String::new(), notice),
            Err(error) => (error, String::new()),
        };
        d.set("error", &GString::from(&error));
        d.set("notice", &GString::from(&notice));
        d
    }
}
