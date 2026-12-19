//! Walls drawn by map points as seen from `GDScript` (T-278): the walls to draw on the
//! map, picking a wall or a point, and the Walls card's edits. Like `lib.rs` this only
//! converts types and runs inside Godot, so the `GDScript` unit tests in `godot/tests/`
//! cover it.

use godot::prelude::*;

use crate::TrackSession;
use crate::glue::{index, made, outcome, points};
use crate::session::FreeWallView;

/// A map position as the session takes it.
fn map(at: Vector2) -> [f64; 2] {
    [f64::from(at.x), f64::from(at.y)]
}

/// One wall as `{id, number, kind, label, height, thickness, length, points}`.
fn free_wall_dict(v: FreeWallView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&v.id));
    d.set("number", v.number as i64);
    d.set("kind", &GString::from(v.kind));
    d.set("label", &GString::from(v.label));
    d.set("height", v.height_m);
    d.set("thickness", v.thickness_m);
    d.set("length", v.length_m);
    d.set("points", &points(v.points));
    d
}

/// A string reply: the text, or "" for none.
fn text(found: Option<String>) -> GString {
    found.map_or_else(GString::new, |s| GString::from(&s))
}

/// Queries and edits of walls drawn by map points.
#[godot_api(secondary)]
impl TrackSession {
    /// Every wall drawn by map points as a dictionary (see `free_wall_dict`), in the
    /// order added.
    #[func]
    fn free_walls(&self) -> VarArray {
        let mut list = VarArray::new();
        for v in self.session.free_walls() {
            list.push(&free_wall_dict(v).to_variant());
        }
        list
    }

    /// The id of the map wall within `radius_m` of map position `at`, or "".
    #[func]
    fn free_wall_at(&self, at: Vector2, radius_m: f64) -> GString {
        text(self.session.free_wall_at(map(at), radius_m))
    }

    /// The handle id (`f1/2`) of the map wall point within `radius_m` of `at`, or "".
    #[func]
    fn free_wall_handle_at(&self, at: Vector2, radius_m: f64) -> GString {
        text(self.session.free_wall_handle_at(map(at), radius_m))
    }

    /// Adds a `kind` wall along the map `line`; returns `{id, error}`.
    #[func]
    fn add_free_wall(&mut self, kind: GString, line: PackedVector2Array) -> VarDictionary {
        let line: Vec<[f64; 2]> = line.as_slice().iter().map(|p| map(*p)).collect();
        made(self.session.add_free_wall(&kind.to_string(), &line))
    }

    /// Drags map wall point `handle` to `at`. Returns "" or the reason.
    #[func]
    fn move_free_wall_handle(&mut self, handle: GString, at: Vector2) -> GString {
        outcome(
            self.session
                .move_free_wall_handle(&handle.to_string(), map(at)),
        )
    }

    /// Adds a point to map wall `id` where `at` lies. Returns "" or the reason.
    #[func]
    fn add_free_wall_point_at(&mut self, id: GString, at: Vector2) -> GString {
        outcome(
            self.session
                .add_free_wall_point_at(&id.to_string(), map(at)),
        )
    }

    /// Removes point `point` of map wall `id`. Returns "" or the reason.
    #[func]
    fn remove_free_wall_point(&mut self, id: GString, point: i64) -> GString {
        outcome(
            self.session
                .remove_free_wall_point(&id.to_string(), index(point)),
        )
    }

    /// Changes map wall `id`'s kind. Returns "" or the reason.
    #[func]
    fn set_free_wall_kind(&mut self, id: GString, kind: GString) -> GString {
        outcome(
            self.session
                .set_free_wall_kind(&id.to_string(), &kind.to_string()),
        )
    }

    /// Sets map wall `id`'s height, metres. Returns "" or the reason.
    #[func]
    fn set_free_wall_height(&mut self, id: GString, height_m: f64) -> GString {
        outcome(self.session.set_free_wall_height(&id.to_string(), height_m))
    }

    /// Removes map wall `id`. Returns "" or the reason.
    #[func]
    fn remove_free_wall(&mut self, id: GString) -> GString {
        outcome(self.session.remove_free_wall(&id.to_string()))
    }
}
