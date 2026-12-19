//! The pit lane as seen from `GDScript` (T-039): the lane, boxes and limiter to draw,
//! its handles on the map, and the pit lane tools' edits. Like `lib.rs` this only
//! converts types and runs inside Godot, so the `GDScript` unit tests in `godot/tests/`
//! cover it.

use godot::prelude::*;

use crate::TrackSession;
use crate::glue::{field_list, index, outcome, points, to_json};
use crate::session::{PitHandleView, PitView};

/// A map position from Godot as the session's `[x, y]`.
fn map(at: Vector2) -> [f64; 2] {
    [f64::from(at.x), f64::from(at.y)]
}

/// A line across the lane as a two-point packed array `[left, right]`.
fn across(line: [[f32; 2]; 2]) -> PackedVector2Array {
    points(line.to_vec())
}

/// The built lane as `{centre, left, right, boxes, box_rects, limiter, element_starts, warnings,
/// boxes_wanted, can_export, error}`; `limiter` and `element_starts` are arrays of
/// two-point lines across the lane.
fn view_dict(view: PitView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("centre", &points(view.centre));
    d.set("left", &points(view.left));
    d.set("right", &points(view.right));
    d.set("boxes", &points(view.boxes));
    let mut rects = VarArray::new();
    for rect in view.box_rects {
        rects.push(&points(rect.to_vec()).to_variant());
    }
    d.set("box_rects", &rects);
    let mut limiter = VarArray::new();
    for line in view.limiter {
        limiter.push(&across(line).to_variant());
    }
    d.set("limiter", &limiter);
    let mut starts = VarArray::new();
    for line in view.element_starts {
        starts.push(&across(line).to_variant());
    }
    d.set("element_starts", &starts);
    let warnings: PackedStringArray = view.warnings.iter().map(GString::from).collect();
    d.set("warnings", &warnings);
    d.set(
        "boxes_wanted",
        i64::try_from(view.boxes_wanted).unwrap_or(i64::MAX),
    );
    d.set("can_export", view.can_export);
    d.set("error", "");
    d
}

/// One pit lane handle as `{id, kind, at}`.
fn handle_dict(h: &PitHandleView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&h.id));
    d.set("kind", h.kind);
    d.set("at", Vector2::new(h.at[0], h.at[1]));
    d
}

/// Pit lane queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// True when the track has a pit lane.
    #[func]
    fn has_pit_lane(&self) -> bool {
        self.session.has_pit_lane()
    }

    /// Adds a pit lane beside main element `at`.
    #[func]
    fn add_pit_lane(&mut self, at: i64) -> GString {
        outcome(self.session.add_pit_lane(index(at)))
    }

    /// Where merge `end` (`entry` or `exit`) joins the track, as an inspector line; empty if none.
    #[func]
    fn pit_merge_place(&self, end: GString) -> GString {
        GString::from(&self.session.pit_merge_place(&end.to_string()))
    }

    /// Removes the pit lane.
    #[func]
    fn remove_pit_lane(&mut self) -> GString {
        outcome(self.session.remove_pit_lane())
    }

    /// The built lane (see `view_dict`); empty without a pit lane, and only
    /// `{error}` when the lane does not build.
    #[func]
    fn pit_view(&self) -> VarDictionary {
        match self.session.pit_view() {
            None => VarDictionary::new(),
            Some(Ok(view)) => view_dict(view),
            Some(Err(error)) => {
                let mut d = VarDictionary::new();
                d.set("error", &GString::from(&error));
                d
            }
        }
    }

    /// The lane's handles on the map; see `handle_dict` for each entry's keys.
    #[func]
    fn pit_handles(&self) -> VarArray {
        let mut list = VarArray::new();
        for h in self.session.pit_handles() {
            list.push(&handle_dict(&h).to_variant());
        }
        list
    }

    /// The id of the handle nearest map position `at` within `radius_m` metres, or empty.
    #[func]
    fn pit_handle_at(&self, at: Vector2, radius_m: f64) -> GString {
        GString::from(
            &self
                .session
                .pit_handle_at(map(at), radius_m)
                .unwrap_or_default(),
        )
    }

    /// Drags handle `id` to map position `at`; one drag is one undo step.
    #[func]
    fn move_pit_handle(&mut self, id: GString, at: Vector2) -> GString {
        outcome(self.session.move_pit_handle(&id.to_string(), map(at)))
    }

    /// Adds a blend point where a tap at `at` lands on the nearer blend. Returns
    /// `{id, error}`: the new handle's id on success, else an empty id and the reason.
    #[func]
    fn add_blend_point_at(&mut self, at: Vector2) -> VarDictionary {
        let (id, error) = match self.session.add_blend_point_at(map(at)) {
            Ok(id) => (id, String::new()),
            Err(error) => (String::new(), error),
        };
        let mut d = VarDictionary::new();
        d.set("id", &GString::from(&id));
        d.set("error", &GString::from(&error));
        d
    }

    /// Removes blend point handle `id`.
    #[func]
    fn remove_pit_handle(&mut self, id: GString) -> GString {
        outcome(self.session.remove_pit_handle(&id.to_string()))
    }

    /// Puts the `end` (`entry` or `exit`) blend back to its default curve.
    #[func]
    fn reset_blend(&mut self, end: GString) -> GString {
        outcome(self.session.reset_blend(&end.to_string()))
    }

    /// The body elements' type names, in order.
    #[func]
    fn pit_element_kinds(&self) -> PackedStringArray {
        self.session
            .pit_element_kinds()
            .into_iter()
            .map(GString::from)
            .collect()
    }

    /// The editable fields of body element `at`, empty past the end.
    #[func]
    fn pit_element_fields(&self, at: i64) -> VarArray {
        field_list(&self.session.pit_element_fields(index(at)))
    }

    /// Adds a body element of type `kind` at `at`.
    #[func]
    fn insert_pit_element(&mut self, kind: GString, at: i64) -> GString {
        outcome(
            self.session
                .insert_pit_element(&kind.to_string(), index(at)),
        )
    }

    /// Removes body element `at`.
    #[func]
    fn remove_pit_element(&mut self, at: i64) -> GString {
        outcome(self.session.remove_pit_element(index(at)))
    }

    /// Changes body element `at` to type `kind`.
    #[func]
    fn change_pit_kind(&mut self, at: i64, kind: GString) -> GString {
        outcome(self.session.change_pit_kind(index(at), &kind.to_string()))
    }

    /// Sets field `name` of body element `at`.
    #[func]
    fn set_pit_field(&mut self, at: i64, name: GString, value: Variant) -> GString {
        let result = to_json(&value)
            .and_then(|v| self.session.set_pit_field(index(at), &name.to_string(), v));
        outcome(result)
    }

    /// The `group` settings (`lane`, `entry` or `exit`); each field's `name` is its path.
    #[func]
    fn pit_settings(&self, group: GString) -> VarArray {
        field_list(&self.session.pit_settings(&group.to_string()))
    }

    /// Sets the setting at `path` (a `name` from `pit_settings`).
    #[func]
    fn set_pit_setting(&mut self, path: GString, value: Variant) -> GString {
        let result =
            to_json(&value).and_then(|v| self.session.set_pit_setting(&path.to_string(), v));
        outcome(result)
    }
}
