//! Tree bands as seen from `GDScript` (T-043): the bands and trees to draw on the map,
//! picking a band or an end, the Trees card's and inspector's edits, and the core's
//! limits for the controls (NFR-18). Like `lib.rs` this only converts types and runs
//! inside Godot, so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use stb_core::scenery::MAX_TREE_SEED;

use crate::TrackSession;
use crate::glue::{made, outcome, points};
use crate::session::{Session, TreeBandView};

// Placed structures (T-047) have a bridge file of their own beside this one; it is
// declared here so `lib.rs` stays within its size limit.
#[path = "structure_api.rs"]
mod structure_api;

/// A map position as the session takes it.
fn map(at: Vector2) -> [f64; 2] {
    [f64::from(at.x), f64::from(at.y)]
}

/// Name and value pairs as a dictionary.
fn pairs(list: &[(&'static str, f64)]) -> VarDictionary {
    let mut d = VarDictionary::new();
    for (name, value) in list {
        d.set(*name, *value);
    }
    d
}

/// One band as `{id, number, side, rules, weights, seed, length, outline, start, end,
/// error}`; `start` and `end` are the handles' map points (absent when it does not fit).
fn band_dict(v: TreeBandView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&v.id));
    d.set("number", v.number as i64);
    d.set("side", &GString::from(v.side));
    d.set("rules", &pairs(&v.rules));
    d.set("weights", &pairs(&v.weights));
    d.set("seed", i64::from(v.seed));
    d.set("length", v.length_m);
    if let Some((start, end)) = v.ends() {
        d.set("start", Vector2::new(start[0], start[1]));
        d.set("end", Vector2::new(end[0], end[1]));
    }
    d.set("outline", &points(v.outline));
    d.set("error", &GString::from(&v.error));
    d
}

/// Names as a string array.
fn names(list: Vec<&'static str>) -> PackedStringArray {
    list.into_iter().map(GString::from).collect()
}

/// Tree band queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The tree species' save names, in chooser order.
    #[func]
    fn tree_species_names() -> PackedStringArray {
        names(Session::tree_species_names())
    }

    /// The tree species' words, in chooser order.
    #[func]
    fn tree_species_labels() -> PackedStringArray {
        names(Session::tree_species_labels())
    }

    /// The band rules' names, in inspector order.
    #[func]
    fn tree_rule_names() -> PackedStringArray {
        names(Session::tree_rule_names())
    }

    /// The least and most rule `name` may be, as (x, y); (0, 0) for an unknown rule.
    #[func]
    fn tree_rule_range(name: GString) -> Vector2 {
        let (low, high) = Session::tree_rule_range(&name.to_string()).unwrap_or_default();
        Vector2::new(low as f32, high as f32)
    }

    /// The largest seed a band takes.
    #[func]
    fn tree_max_seed() -> i64 {
        i64::from(MAX_TREE_SEED)
    }

    /// Every band as a dictionary (see `band_dict`), in the order added.
    #[func]
    fn tree_bands(&self) -> VarArray {
        let mut list = VarArray::new();
        for v in self.session.tree_bands() {
            list.push(&band_dict(v).to_variant());
        }
        list
    }

    /// Every tree as `{points, species}`: map positions and species indexes, in step.
    #[func]
    fn tree_points(&self) -> VarDictionary {
        let (at, species) = self.session.tree_points();
        let mut d = VarDictionary::new();
        d.set("points", &points(at));
        d.set("species", &PackedByteArray::from(species.as_slice()));
        d
    }

    /// The id of the band whose outline holds map position `at`, or "".
    #[func]
    fn tree_band_at(&self, at: Vector2) -> GString {
        self.session
            .tree_band_at(map(at))
            .map_or_else(GString::new, |s| GString::from(&s))
    }

    /// The handle id (`t1/start`) of the band end within `radius_m` of `at`, or "".
    #[func]
    fn tree_handle_at(&self, at: Vector2, radius_m: f64) -> GString {
        self.session
            .tree_handle_at(map(at), radius_m)
            .map_or_else(GString::new, |s| GString::from(&s))
    }

    /// Adds a band beside the road from `from` to `to`, at the default gap or, with
    /// `free_gap`, as far from the road as `from` is; returns `{id, error}`.
    #[func]
    fn add_tree_band_between(
        &mut self,
        from: Vector2,
        to: Vector2,
        free_gap: bool,
    ) -> VarDictionary {
        made(
            self.session
                .add_tree_band_between(map(from), map(to), free_gap),
        )
    }

    /// Drags band end `handle` to the road beside `at`. Returns "" or the reason.
    #[func]
    fn move_tree_handle(&mut self, handle: GString, at: Vector2) -> GString {
        outcome(self.session.move_tree_handle(&handle.to_string(), map(at)))
    }

    /// Sets rule `rule` of band `id` to `value`. Returns "" or the reason.
    #[func]
    fn set_tree_rule(&mut self, id: GString, rule: GString, value: f64) -> GString {
        outcome(
            self.session
                .set_tree_rule(&id.to_string(), &rule.to_string(), value),
        )
    }

    /// Sets the weight of `species` in band `id`'s mix. Returns "" or the reason.
    #[func]
    fn set_tree_weight(&mut self, id: GString, species: GString, weight: f64) -> GString {
        outcome(
            self.session
                .set_tree_weight(&id.to_string(), &species.to_string(), weight),
        )
    }

    /// Moves band `id` to `side` (`left` or `right`). Returns "" or the reason.
    #[func]
    fn set_tree_side(&mut self, id: GString, side: GString) -> GString {
        outcome(
            self.session
                .set_tree_side(&id.to_string(), &side.to_string()),
        )
    }

    /// Sets band `id`'s seed. Returns "" or the reason.
    #[func]
    fn set_tree_seed(&mut self, id: GString, seed: i64) -> GString {
        outcome(self.session.set_tree_seed(&id.to_string(), seed))
    }

    /// Removes band `id`. Returns "" or the reason.
    #[func]
    fn remove_tree_band(&mut self, id: GString) -> GString {
        outcome(self.session.remove_tree_band(&id.to_string()))
    }
}
