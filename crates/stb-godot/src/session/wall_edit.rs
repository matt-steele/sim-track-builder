//! Editing walls from the map and the inspector (T-022): add a wall between two
//! clicks, drag either end along the road, and change its kind, side, height or gap.
//! Each edit is an undo step, with drags merged.

use stb_core::editor::WallEnd;
use stb_core::layout::station_s;
use stb_core::pit::Side;
use stb_core::wall::{DEFAULT_OFFSET_M, MAX_OFFSET_M, MIN_WALL_LENGTH_M};

use super::line::to_plan;
use super::wall::{WALL_END, WALL_HANDLE_SEPARATOR, WALL_START, kind_named, side_named};
use super::{Session, describe_error};

/// Why two clicks too close together along the road make no wall.
const TOO_CLOSE: &str = "click further along the road for the wall's end";

/// How far along the road a dragged wall end may move in one step, metres (T-153).
/// The end follows the pointer only along the stretch it is on, so passing close to a
/// different road (an infield road, the other leg of a hairpin) never snaps it across.
pub(super) const DRAG_REACH_M: f64 = 300.0;
/// How far from a new wall's first click its second may land along the road, metres.
const ADD_REACH_M: f64 = 1500.0;

/// Where a click lies against the road: its centreline distance, which side, and the
/// gap from that side's edge (0 on the road).
pub(super) struct RoadSpot {
    /// Centreline distance, metres.
    pub(super) s: f64,
    /// The side of the road it is on.
    pub(super) side: Side,
    /// Metres beyond that side's edge.
    pub(super) gap_m: f64,
}

impl Session {
    /// Where map position `at` lies against the road: the nearest road anywhere when
    /// `near` is `None`, otherwise only within `reach_m` along the road of the
    /// centreline distance `s` in `near = Some((s, reach_m))`.
    pub(super) fn wall_spot(&self, at: [f64; 2], near: Option<(f64, f64)>) -> RoadSpot {
        let layout = self.editor.layout();
        let (x, y) = to_plan(at);
        let (s, offset) = match near {
            Some((around_s, reach_m)) => layout.position_near(x, y, around_s, reach_m),
            None => layout.position_of(x, y, None),
        };
        let side = if offset >= 0.0 {
            Side::Left
        } else {
            Side::Right
        };
        let gap_m = offset.abs() - layout.track_at(s).edge_m(side);
        RoadSpot {
            s,
            side,
            gap_m: gap_m.max(0.0),
        }
    }

    /// Where two clicks put something that runs along the road (a wall, a tree band):
    /// the first click's spot, and the span between the clicks in the driving
    /// direction. The second click stays on the road the first was on (T-153); on a
    /// circuit the shorter way round is taken, so the clicks may come in either order.
    /// `None` when the clicks are less than [`MIN_WALL_LENGTH_M`] apart along the road,
    /// which on a circuit would otherwise make a whole lap.
    pub(super) fn click_span(
        &self,
        from: [f64; 2],
        to: [f64; 2],
    ) -> Option<(RoadSpot, (f64, f64))> {
        let start = self.wall_spot(from, None);
        let end = self.wall_spot(to, Some((start.s, ADD_REACH_M)));
        let layout = self.editor.layout();
        let ahead = (end.s - start.s).rem_euclid(layout.length_m);
        if ahead.min(layout.length_m - ahead) < MIN_WALL_LENGTH_M {
            return None;
        }
        // The span runs in the driving direction; flip clicks made against it.
        let backwards = if layout.closed {
            ahead > layout.length_m / 2.0
        } else {
            end.s < start.s
        };
        let span = if backwards {
            (end.s, start.s)
        } else {
            (start.s, end.s)
        };
        Some((start, span))
    }

    /// The centreline distance of wall `id`'s `end`, or `None` for an unknown wall or
    /// an end whose element is gone.
    pub(super) fn wall_end_s(&self, id: &str, end: WallEnd) -> Option<f64> {
        let doc = self.editor.document();
        let wall = doc.walls().iter().find(|w| w.id == id)?;
        let station = match end {
            WallEnd::Start => &wall.start,
            WallEnd::End => &wall.end,
        };
        station_s(station, doc.ids(), self.editor.layout())
    }

    /// Adds a wall of `kind` from the road beside map position `from` to the road
    /// beside `to`, on the side of the road `from` is on. The gap is the default
    /// ([`DEFAULT_OFFSET_M`]) unless `free_gap` is set (Shift held), when it is as far
    /// from the road as `from` is (U-17). On a circuit it takes the shorter way round,
    /// so the clicks may come in either order. Returns its id.
    ///
    /// # Errors
    /// An unknown kind or a refused edit, as text.
    pub fn add_wall_between(
        &mut self,
        kind: &str,
        from: [f64; 2],
        to: [f64; 2],
        free_gap: bool,
    ) -> Result<String, String> {
        let kind = kind_named(kind)?;
        let (start, span) = self
            .click_span(from, to)
            .ok_or_else(|| TOO_CLOSE.to_owned())?;
        let gap_m = if free_gap && start.gap_m > 0.0 {
            start.gap_m.min(MAX_OFFSET_M)
        } else {
            DEFAULT_OFFSET_M
        };
        let now = self.now();
        self.editor
            .add_wall((kind, start.side), span, gap_m, now)
            .map_err(describe_error)
    }

    /// Drags wall end `handle` (`w1/start` or `w1/end`) to the road beside map position `at`.
    ///
    /// # Errors
    /// A bad handle id or a refused edit, as text.
    pub fn move_wall_handle(&mut self, handle: &str, at: [f64; 2]) -> Result<(), String> {
        // A wall drawn by map points moves its point to the pointer, wherever that is.
        if let Some((id, tail)) = handle.split_once(WALL_HANDLE_SEPARATOR)
            && self.is_free_wall(id)
        {
            return self.move_free_wall_handle(id, tail, at);
        }
        // A curve point's handle drags the point, not an end.
        if let Some((id, index)) = super::wall::point::parse_point_handle(handle) {
            return self.move_wall_point(id, index, at);
        }
        let (id, end) = handle
            .split_once(WALL_HANDLE_SEPARATOR)
            .ok_or_else(|| format!("unknown wall handle `{handle}`"))?;
        let end = match end {
            WALL_START => WallEnd::Start,
            WALL_END => WallEnd::End,
            _ => return Err(format!("unknown wall handle `{handle}`")),
        };
        // The end follows the pointer only along its own road (T-153).
        let near = self.wall_end_s(id, end).map(|s| (s, DRAG_REACH_M));
        let s = self.wall_spot(at, near).s;
        let now = self.now();
        self.editor
            .move_wall_end(id, end, s, now)
            .map_err(describe_error)
    }

    /// Changes wall `id` to the kind saved as `kind`.
    ///
    /// # Errors
    /// An unknown kind or a refused edit, as text.
    pub fn set_wall_kind(&mut self, id: &str, kind: &str) -> Result<(), String> {
        if self.is_free_wall(id) {
            return self.set_free_wall_kind(id, kind);
        }
        let kind = kind_named(kind)?;
        let now = self.now();
        self.editor
            .set_wall_kind(id, kind, now)
            .map_err(describe_error)
    }

    /// Sets wall `id`'s energy diffusion `layers` and whether the outermost carries the
    /// advertising surface. A wall drawn on the map has none.
    ///
    /// # Errors
    /// A refused edit, as text.
    pub fn set_wall_layers(&mut self, id: &str, layers: i64, ad: bool) -> Result<(), String> {
        if self.is_free_wall(id) {
            return Self::refuse_road_setting();
        }
        // A count that does not fit a byte is out of range; the core names the limit.
        let layers = u8::try_from(layers).unwrap_or(u8::MAX);
        let now = self.now();
        self.editor
            .set_wall_layers(id, (layers, ad), now)
            .map_err(describe_error)
    }

    /// Moves wall `id` to `side` (`left` or `right`) of the road.
    ///
    /// # Errors
    /// An unknown side or a refused edit, as text.
    pub fn set_wall_side(&mut self, id: &str, side: &str) -> Result<(), String> {
        if self.is_free_wall(id) {
            return Self::refuse_road_setting();
        }
        let side = side_named(side)?;
        let now = self.now();
        self.editor
            .set_wall_side(id, side, now)
            .map_err(describe_error)
    }

    /// Sets wall `id`'s height, metres. One drag is one undo step.
    ///
    /// # Errors
    /// A refused edit, as text.
    pub fn set_wall_height(&mut self, id: &str, height_m: f64) -> Result<(), String> {
        if self.is_free_wall(id) {
            return self.set_free_wall_height(id, height_m);
        }
        let now = self.now();
        self.editor
            .set_wall_height(id, height_m, now)
            .map_err(describe_error)
    }

    /// Sets wall `id`'s gap from the road edge, metres. One drag is one undo step.
    ///
    /// # Errors
    /// A refused edit, as text.
    pub fn set_wall_offset(&mut self, id: &str, offset_m: f64) -> Result<(), String> {
        if self.is_free_wall(id) {
            return Self::refuse_road_setting();
        }
        let now = self.now();
        self.editor
            .set_wall_offset(id, offset_m, now)
            .map_err(describe_error)
    }

    /// Removes wall `id`.
    ///
    /// # Errors
    /// An unknown id, as text.
    pub fn remove_wall(&mut self, id: &str) -> Result<(), String> {
        if self.is_free_wall(id) {
            return self.remove_free_wall(id);
        }
        let now = self.now();
        self.editor.remove_wall(id, now).map_err(describe_error)
    }
}

#[cfg(test)]
pub(crate) mod tests;
