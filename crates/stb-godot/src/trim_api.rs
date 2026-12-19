//! Edge trims as seen from `GDScript`: the points to draw on the map, picking one,
//! and the card's and drag's edits, with the core's limit for the controls (NFR-18).
//! Like `lib.rs` this only converts types and runs inside Godot, so the `GDScript`
//! unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use stb_core::trim::MAX_TRIM_M;

use crate::TrackSession;
use crate::glue::outcome;
use crate::session::edge_trim::EdgeTrimView;

/// One trim point as `{index, side, trim, at}`.
fn trim_dict(v: &EdgeTrimView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("index", v.index as i64);
    d.set("side", &GString::from(v.side));
    d.set("trim", v.trim_m);
    d.set("at", Vector2::new(v.at[0], v.at[1]));
    d
}

/// Edge trim queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The most an edge may be trimmed either way, metres.
    #[func]
    fn edge_trim_limit() -> f64 {
        MAX_TRIM_M
    }

    /// Every trim point as a dictionary (see `trim_dict`), in the order added.
    #[func]
    fn edge_trims(&self) -> VarArray {
        let mut list = VarArray::new();
        for v in self.session.edge_trims() {
            list.push(&trim_dict(&v).to_variant());
        }
        list
    }

    /// The index of the trim point within `radius_m` of map position `at`, or -1.
    #[func]
    fn edge_trim_at(&self, at: Vector2, radius_m: f64) -> i64 {
        let at = [f64::from(at.x), f64::from(at.y)];
        self.session
            .edge_trim_at(at, radius_m)
            .map_or(-1, |i| i as i64)
    }

    /// Adds a trim point on the road edge nearest `at`. Returns "" or the reason.
    #[func]
    fn add_edge_trim_at(&mut self, at: Vector2) -> GString {
        let at = [f64::from(at.x), f64::from(at.y)];
        outcome(self.session.add_edge_trim_at(at).map(|_| ()))
    }

    /// Drags trim point `index` to `at`. Returns "" or the reason.
    #[func]
    fn move_edge_trim(&mut self, index: i64, at: Vector2) -> GString {
        let at = [f64::from(at.x), f64::from(at.y)];
        let index = usize::try_from(index).unwrap_or(usize::MAX);
        outcome(self.session.move_edge_trim(index, at))
    }

    /// Removes trim point `index`. Returns "" or the reason.
    #[func]
    fn remove_edge_trim(&mut self, index: i64) -> GString {
        let index = usize::try_from(index).unwrap_or(usize::MAX);
        outcome(self.session.remove_edge_trim(index))
    }
}
