//! Placed structures as seen from `GDScript` (T-047): the structures to draw on the map,
//! picking one, the Structures card's and inspector's edits, and the core's names and
//! limits for the controls (NFR-18). Like `lib.rs` this only converts types and runs
//! inside Godot, so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use crate::TrackSession;
use crate::glue::outcome;
use crate::session::{Session, StructureView};

/// A list of saved names as Godot strings.
fn names(list: Vec<&'static str>) -> PackedStringArray {
    list.into_iter().map(GString::from).collect()
}

/// A map position as the session takes it.
fn map(at: Vector2) -> [f64; 2] {
    [f64::from(at.x), f64::from(at.y)]
}

/// One structure as `{id, number, kind, at, rotation, width, depth, height, corners}`.
fn structure_dict(v: &StructureView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&v.id));
    d.set("number", v.number as i64);
    d.set("kind", &GString::from(v.kind));
    d.set("at", Vector2::new(v.at[0], v.at[1]));
    d.set("rotationDeg", v.rotation_deg);
    d.set("widthM", v.width_m);
    d.set("depthM", v.depth_m);
    d.set("heightM", v.height_m);
    d.set("collides", v.collides);
    d.set("onRoad", v.on_road);
    let corners: PackedVector2Array = v.corners.iter().map(|c| Vector2::new(c[0], c[1])).collect();
    d.set("corners", &corners);
    d
}

/// Placed structure queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The structure kinds' save names, in chooser order.
    #[func]
    fn structure_kind_names() -> PackedStringArray {
        names(Session::structure_kind_names())
    }

    /// The structure kinds' words, in chooser order.
    #[func]
    fn structure_kind_labels() -> PackedStringArray {
        names(Session::structure_kind_labels())
    }

    /// The structure numbers' names, in inspector order.
    #[func]
    fn structure_field_names() -> PackedStringArray {
        names(Session::structure_field_names())
    }

    /// The least and most structure number `name` may be, as (x, y); (0, 0) for an unknown name.
    #[func]
    fn structure_field_range(name: GString) -> Vector2 {
        let (low, high) = Session::structure_field_range(&name.to_string()).unwrap_or_default();
        Vector2::new(low as f32, high as f32)
    }

    /// Every structure as `{id, number, kind, at, rotationDeg, widthM, depthM, heightM,
    /// corners}`, in the order added.
    #[func]
    fn structures(&self) -> VarArray {
        let mut list = VarArray::new();
        for v in self.session.structures() {
            list.push(&structure_dict(&v).to_variant());
        }
        list
    }

    /// The id of the structure map position `at` is over (within `margin_m` of it), or "".
    #[func]
    fn structure_at(&self, at: Vector2, margin_m: f64) -> GString {
        self.session
            .structure_at(map(at), margin_m)
            .map_or_else(GString::new, |id| GString::from(&id))
    }

    /// Adds a structure of kind `kind` at map position `at`; returns `{id, error}` (one is empty).
    #[func]
    fn add_structure_at(&mut self, kind: GString, at: Vector2) -> VarDictionary {
        let (id, error) = match self.session.add_structure_at(&kind.to_string(), map(at)) {
            Ok(id) => (id, String::new()),
            Err(e) => (String::new(), e),
        };
        let mut d = VarDictionary::new();
        d.set("id", &GString::from(&id));
        d.set("error", &GString::from(&error));
        d
    }

    /// Moves structure `id` to map position `at`. Returns "" or the reason.
    #[func]
    fn move_structure(&mut self, id: GString, at: Vector2) -> GString {
        outcome(self.session.move_structure(&id.to_string(), map(at)))
    }

    /// Sets number `field` of structure `id`. Returns "" or the reason.
    #[func]
    fn set_structure_number(&mut self, id: GString, field: GString, value: f64) -> GString {
        outcome(
            self.session
                .set_structure_number(&id.to_string(), &field.to_string(), value),
        )
    }

    /// Changes structure `id` to kind `kind`. Returns "" or the reason.
    #[func]
    fn set_structure_kind(&mut self, id: GString, kind: GString) -> GString {
        outcome(
            self.session
                .set_structure_kind(&id.to_string(), &kind.to_string()),
        )
    }

    /// Sets whether cars collide with structure `id`. Returns "" or the reason.
    #[func]
    fn set_structure_collides(&mut self, id: GString, collides: bool) -> GString {
        outcome(
            self.session
                .set_structure_collides(&id.to_string(), collides),
        )
    }

    /// Sets whether structure `id` stands on the road surface (a bridge deck, the pit
    /// road) instead of the ground. Returns "" or the reason.
    #[func]
    fn set_structure_on_road(&mut self, id: GString, on_road: bool) -> GString {
        outcome(self.session.set_structure_on_road(&id.to_string(), on_road))
    }

    /// Removes structure `id`. Returns "" or the reason.
    #[func]
    fn remove_structure(&mut self, id: GString) -> GString {
        outcome(self.session.remove_structure(&id.to_string()))
    }
}
