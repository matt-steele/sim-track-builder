//! Sector lines as seen from `GDScript` (T-024): the lines to draw on the map, picking
//! one, and the Timing card's edits, plus the core's limit for the controls (NFR-18).
//! Like `lib.rs` this only converts types and runs inside Godot, so the `GDScript`
//! unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use crate::TrackSession;
use crate::glue::outcome;
use crate::session::{SectorView, Session};

/// A map position as the session takes it.
fn map(at: Vector2) -> [f64; 2] {
    [f64::from(at.x), f64::from(at.y)]
}

/// A map point as a `Vector2`.
fn vector(p: [f32; 2]) -> Vector2 {
    Vector2::new(p[0], p[1])
}

/// One sector line as `{id, number, s, from_timing, left, right}`.
fn sector_dict(v: &SectorView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&v.id));
    d.set("number", v.number as i64);
    d.set("s", v.s);
    d.set("from_timing", v.from_timing_m);
    d.set("left", vector(v.left));
    d.set("right", vector(v.right));
    d
}

/// Sector line queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The most sector lines a track may have.
    #[func]
    fn max_sector_lines() -> i64 {
        Session::max_sector_lines() as i64
    }

    /// The shortest sector allowed, metres.
    #[func]
    fn min_sector_gap() -> f64 {
        Session::min_sector_gap_m()
    }

    /// Whether the track is timed automatically (no lines placed by the user).
    #[func]
    fn sectors_automatic(&self) -> bool {
        self.session.sectors_automatic()
    }

    /// Every placed sector line as a dictionary (see `sector_dict`), along the layout.
    #[func]
    fn sector_lines(&self) -> VarArray {
        let mut list = VarArray::new();
        for v in self.session.sector_views() {
            list.push(&sector_dict(&v).to_variant());
        }
        list
    }

    /// The id of the sector line within `reach_m` of map position `at`, or "".
    #[func]
    fn sector_at(&self, at: Vector2, reach_m: f64) -> GString {
        self.session
            .sector_at(map(at), reach_m)
            .map_or_else(GString::new, |id| GString::from(&id))
    }

    /// Adds a sector line at map position `at`; returns `{id, error}` (one is empty).
    #[func]
    fn add_sector_line_at(&mut self, at: Vector2) -> VarDictionary {
        let (id, error) = match self.session.add_sector_line_at(map(at)) {
            Ok(id) => (id, String::new()),
            Err(e) => (String::new(), e),
        };
        let mut d = VarDictionary::new();
        d.set("id", &GString::from(&id));
        d.set("error", &GString::from(&error));
        d
    }

    /// Drags sector line `id` to map position `at`. Returns "" or the reason.
    #[func]
    fn move_sector_line(&mut self, id: GString, at: Vector2) -> GString {
        outcome(self.session.move_sector_line(&id.to_string(), map(at)))
    }

    /// Removes sector line `id`. Returns "" or the reason.
    #[func]
    fn remove_sector_line(&mut self, id: GString) -> GString {
        outcome(self.session.remove_sector_line(&id.to_string()))
    }

    /// Places the automatic sectors as two real lines (T-137). Returns "" or the reason.
    #[func]
    fn add_automatic_sectors(&mut self) -> GString {
        outcome(self.session.add_automatic_sectors())
    }

    /// The separate timing line to draw as `{left, right, past_start}`, or an empty
    /// dictionary when the start line is the timing line (T-140).
    #[func]
    fn timing_line_view(&self) -> VarDictionary {
        let mut d = VarDictionary::new();
        if let Some(v) = self.session.timing_line_view() {
            d.set("left", vector(v.left));
            d.set("right", vector(v.right));
            d.set("past_start", v.past_start_m);
        }
        d
    }

    /// Whether map position `at` is on the separate timing line, within `reach_m`.
    #[func]
    fn timing_line_at(&self, at: Vector2, reach_m: f64) -> bool {
        self.session.timing_line_at(map(at), reach_m)
    }

    /// Puts the separate timing line across the road at map position `at` (or drags
    /// it there). Returns "" or the reason.
    #[func]
    fn set_timing_line_at(&mut self, at: Vector2) -> GString {
        outcome(self.session.set_timing_line_at(map(at)))
    }

    /// Makes the start line the timing line again. Returns "" or the reason.
    #[func]
    fn clear_timing_line(&mut self) -> GString {
        outcome(self.session.clear_timing_line())
    }

    /// Makes the straight at map position `at` the start/finish and puts the start
    /// line there (T-139). Returns "" or the reason.
    #[func]
    fn place_start_at(&mut self, at: Vector2) -> GString {
        outcome(self.session.place_start_at(map(at)))
    }

    /// Times the lap automatically again. Returns "" or the reason.
    #[func]
    fn use_automatic_sectors(&mut self) -> GString {
        outcome(self.session.use_automatic_sectors())
    }
}
