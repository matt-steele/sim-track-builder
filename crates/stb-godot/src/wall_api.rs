//! Walls as seen from `GDScript` (T-022): the walls to draw on the map, picking a
//! wall or an end, the Walls card's and inspector's edits, and the core's limits for
//! the controls (NFR-18). Like `lib.rs` this only converts types and runs inside
//! Godot, so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use stb_core::wall::{MAX_HEIGHT_M, MAX_LAYERS, MAX_OFFSET_M, MIN_HEIGHT_M};

use crate::TrackSession;
use crate::glue::{made, outcome, points};
use crate::session::{Session, WallView};

/// A map position as the session takes it.
fn map(at: Vector2) -> [f64; 2] {
    [f64::from(at.x), f64::from(at.y)]
}

/// One wall as `{id, number, kind, label, side, offset, height, thickness, layers, ad, length,
/// curve_points, points, error, free}`; `free` marks a wall drawn by map points.
fn wall_dict(v: WallView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&v.id));
    d.set("number", v.number as i64);
    d.set("kind", &GString::from(v.kind));
    d.set("label", &GString::from(v.label));
    d.set("side", &GString::from(v.side));
    d.set("offset", v.offset_m);
    d.set("height", v.height_m);
    d.set("thickness", v.thickness_m);
    d.set("layers", i64::from(v.layers));
    d.set("ad", v.ad);
    d.set("length", v.length_m);
    d.set("curve_points", &points(v.curve_points));
    d.set("points", &points(v.points));
    d.set("error", &GString::from(&v.error));
    d.set("free", v.free);
    d
}

/// A string reply: the text, or "" for none.
fn text(found: Option<String>) -> GString {
    found.map_or_else(GString::new, |s| GString::from(&s))
}

/// Wall queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The wall kinds' save names, in chooser order.
    #[func]
    fn wall_kind_names() -> PackedStringArray {
        Session::wall_kind_names()
            .into_iter()
            .map(GString::from)
            .collect()
    }

    /// The wall kinds' words, in chooser order.
    #[func]
    fn wall_kind_labels() -> PackedStringArray {
        Session::wall_kind_labels()
            .into_iter()
            .map(GString::from)
            .collect()
    }

    /// The lowest a wall may be, metres.
    #[func]
    fn wall_min_height() -> f64 {
        MIN_HEIGHT_M
    }

    /// The tallest a wall may be, metres.
    #[func]
    fn wall_max_height() -> f64 {
        MAX_HEIGHT_M
    }

    /// The furthest a wall may stand from the road edge, metres.
    #[func]
    fn wall_max_offset() -> f64 {
        MAX_OFFSET_M
    }

    /// Every wall as a dictionary (see `wall_dict`), in the order added.
    #[func]
    fn walls(&self) -> VarArray {
        let mut list = VarArray::new();
        for v in self.session.walls() {
            list.push(&wall_dict(v).to_variant());
        }
        list
    }

    /// The id of the wall within `radius_m` of map position `at`, or "".
    #[func]
    fn wall_at(&self, at: Vector2, radius_m: f64) -> GString {
        text(self.session.wall_at(map(at), radius_m))
    }

    /// The handle id (`w1/start`) of the wall end within `radius_m` of `at`, or "".
    #[func]
    fn wall_handle_at(&self, at: Vector2, radius_m: f64) -> GString {
        text(self.session.wall_handle_at(map(at), radius_m))
    }

    /// Adds a `kind` wall beside the road from `from` to `to`, at the default gap or, with
    /// `free_gap`, as far from the road as `from` is; returns `{id, error}`.
    #[func]
    fn add_wall_between(
        &mut self,
        kind: GString,
        from: Vector2,
        to: Vector2,
        free_gap: bool,
    ) -> VarDictionary {
        made(
            self.session
                .add_wall_between(&kind.to_string(), map(from), map(to), free_gap),
        )
    }

    /// Adds a `kind` wall along the map `line`, anywhere (not beside the road), as map
    /// points; returns `{id, error}`.
    #[func]
    fn add_free_wall(&mut self, kind: GString, line: PackedVector2Array) -> VarDictionary {
        let line: Vec<[f64; 2]> = line.as_slice().iter().map(|p| map(*p)).collect();
        made(self.session.add_free_wall(&kind.to_string(), &line))
    }

    /// Drags wall end `handle` to the road beside `at`. Returns "" or the reason.
    #[func]
    fn move_wall_handle(&mut self, handle: GString, at: Vector2) -> GString {
        outcome(self.session.move_wall_handle(&handle.to_string(), map(at)))
    }

    /// The road wall end `handle` follows while dragged, as `{stretch, anchor}` (the
    /// centreline within the drag's reach, and where the end stands on it), or an empty
    /// dictionary for an unknown handle.
    #[func]
    fn wall_follow(&self, handle: GString) -> VarDictionary {
        let mut d = VarDictionary::new();
        if let Some(follow) = self.session.wall_follow(&handle.to_string()) {
            d.set("stretch", &points(follow.stretch));
            d.set("anchor", Vector2::new(follow.anchor[0], follow.anchor[1]));
        }
        d
    }

    /// Adds a curve point to wall `id` where `at` lies on it. Returns "" or the reason.
    #[func]
    fn add_wall_point_at(&mut self, id: GString, at: Vector2) -> GString {
        outcome(self.session.add_wall_point_at(&id.to_string(), map(at)))
    }

    /// Removes curve point `index` of wall `id`. Returns "" or the reason.
    #[func]
    fn remove_wall_point(&mut self, id: GString, index: i64) -> GString {
        let index = usize::try_from(index).unwrap_or(usize::MAX);
        outcome(self.session.remove_wall_point(&id.to_string(), index))
    }

    /// Changes wall `id`'s kind. Returns "" or the reason.
    #[func]
    fn set_wall_kind(&mut self, id: GString, kind: GString) -> GString {
        outcome(
            self.session
                .set_wall_kind(&id.to_string(), &kind.to_string()),
        )
    }

    /// Moves wall `id` to `side` (`left` or `right`). Returns "" or the reason.
    #[func]
    fn set_wall_side(&mut self, id: GString, side: GString) -> GString {
        outcome(
            self.session
                .set_wall_side(&id.to_string(), &side.to_string()),
        )
    }

    /// Sets wall `id`'s height, metres. Returns "" or the reason.
    #[func]
    fn set_wall_height(&mut self, id: GString, height_m: f64) -> GString {
        outcome(self.session.set_wall_height(&id.to_string(), height_m))
    }

    /// Sets wall `id`'s energy diffusion layers and advertising surface. Returns "" or
    /// the reason.
    #[func]
    fn set_wall_layers(&mut self, id: GString, layers: i64, ad: bool) -> GString {
        outcome(self.session.set_wall_layers(&id.to_string(), layers, ad))
    }

    /// The most diffusion layers a metal barrier may have.
    #[func]
    fn wall_max_layers() -> i64 {
        i64::from(MAX_LAYERS)
    }

    /// Sets wall `id`'s gap from the road edge, metres. Returns "" or the reason.
    #[func]
    fn set_wall_offset(&mut self, id: GString, offset_m: f64) -> GString {
        outcome(self.session.set_wall_offset(&id.to_string(), offset_m))
    }

    /// Removes wall `id`. Returns "" or the reason.
    #[func]
    fn remove_wall(&mut self, id: GString) -> GString {
        outcome(self.session.remove_wall(&id.to_string()))
    }
}
