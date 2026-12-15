//! Rearranging elements as seen from `GDScript` (U-06): duplicate, move and split, and
//! the split marker's two queries (where it is drawn, and where a map point puts it).
//! Like `lib.rs` this only converts types and runs inside Godot, so the `GDScript`
//! unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use crate::TrackSession;
use crate::glue::{index, outcome};
use crate::session::Session;

/// Element duplicate, move and split.
#[godot_api(secondary)]
impl TrackSession {
    /// The shortest either half of a split straight may be, metres.
    #[func]
    fn min_split_length() -> f64 {
        Session::min_split_length_m()
    }

    /// Duplicates element `at` after itself; an empty string, or why it failed.
    #[func]
    fn duplicate_element(&mut self, at: i64) -> GString {
        outcome(self.session.duplicate_element(index(at)))
    }

    /// Moves element `from` to index `to`; an empty string, or why it failed.
    #[func]
    fn move_element(&mut self, from: i64, to: i64) -> GString {
        outcome(self.session.move_element(index(from), index(to)))
    }

    /// Splits straight `at` where `fraction` (0 to 1) along it says; an empty string, or why it failed.
    #[func]
    fn split_element(&mut self, at: i64, fraction: f64) -> GString {
        outcome(self.session.split_element(index(at), fraction))
    }

    /// How far along element `at` (0 to 1) map position `pos` lies; -1 when there is no such element.
    #[func]
    fn split_fraction_at(&self, at: i64, pos: Vector2) -> f64 {
        self.session
            .split_fraction_at(index(at), [f64::from(pos.x), f64::from(pos.y)])
            .unwrap_or(-1.0)
    }

    /// The split marker of element `at` at `fraction` as `{left, right}` map points; empty when there is no such element.
    #[func]
    fn split_marker(&self, at: i64, fraction: f64) -> VarDictionary {
        let mut d = VarDictionary::new();
        if let Some((left, right)) = self.session.split_marker(index(at), fraction) {
            d.set("left", Vector2::new(left[0], left[1]));
            d.set("right", Vector2::new(right[0], right[1]));
        }
        d
    }
}
