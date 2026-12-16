//! Terrain curves as seen from `GDScript`: the curves to draw on the map, picking a point
//! or a place on a line, the Land terrain card's and inspector's edits, and the core's
//! limits for the controls (NFR-18). Like `lib.rs` this only converts types and runs
//! inside Godot, so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use stb_core::ground::{MAX_CURVE_FALLOFF_M, MAX_TOP_WIDTH_M, MIN_CURVE_FALLOFF_M};

use crate::TrackSession;
use crate::glue::outcome;
use crate::session::LandCurveView;

/// A map position as the session takes it.
fn map(at: Vector2) -> [f64; 2] {
    [f64::from(at.x), f64::from(at.y)]
}

/// Map positions as a packed array for drawing.
fn positions(list: &[[f32; 2]]) -> PackedVector2Array {
    list.iter().map(|p| Vector2::new(p[0], p[1])).collect()
}

/// One curve as `{id, number, points, heights, line, top_width, falloff}`.
fn curve_dict(v: &LandCurveView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&v.id));
    d.set("number", v.number as i64);
    d.set("points", &positions(&v.points));
    d.set("heights", &PackedFloat64Array::from(v.heights.as_slice()));
    d.set("line", &positions(&v.line));
    d.set("top_width", v.top_width_m);
    d.set("falloff", v.falloff_m);
    d
}

/// A picked curve place as `{id, index}`, or `{id: "", index: -1}` for none.
fn hit_dict(hit: Option<(String, usize)>) -> VarDictionary {
    let (id, index) = hit.map_or((String::new(), -1), |(id, i)| (id, i as i64));
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&id));
    d.set("index", index);
    d
}

/// An index from `GDScript`; a negative one names no point.
fn to_index(i: i64) -> usize {
    usize::try_from(i).unwrap_or(usize::MAX)
}

/// Terrain curve queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The curve width limits as `{max_top, min_falloff, max_falloff}`, metres.
    #[func]
    fn land_curve_limits() -> VarDictionary {
        let mut d = VarDictionary::new();
        d.set("max_top", MAX_TOP_WIDTH_M);
        d.set("min_falloff", MIN_CURVE_FALLOFF_M);
        d.set("max_falloff", MAX_CURVE_FALLOFF_M);
        d
    }

    /// Every terrain curve as `{id, number, points, heights, line, top_width, falloff}`.
    #[func]
    fn land_curves(&self) -> VarArray {
        let mut list = VarArray::new();
        for v in self.session.land_curves() {
            list.push(&curve_dict(&v).to_variant());
        }
        list
    }

    /// The curve point within `radius_m` of map position `at` as `{id, index}`.
    #[func]
    fn land_curve_point_at(&self, at: Vector2, radius_m: f64) -> VarDictionary {
        hit_dict(self.session.land_curve_point_at(map(at), radius_m))
    }

    /// The curve line within `radius_m` of `at` as `{id, index}`, the index a point
    /// inserted there would take.
    #[func]
    fn land_curve_line_at(&self, at: Vector2, radius_m: f64) -> VarDictionary {
        hit_dict(self.session.land_curve_line_at(map(at), radius_m))
    }

    /// Starts a curve at map position `at`; returns `{id, error}` (one is empty).
    #[func]
    fn add_land_curve_at(&mut self, at: Vector2) -> VarDictionary {
        let (id, error) = match self.session.add_land_curve_at(map(at)) {
            Ok(id) => (id, String::new()),
            Err(e) => (String::new(), e),
        };
        let mut d = VarDictionary::new();
        d.set("id", &GString::from(&id));
        d.set("error", &GString::from(&error));
        d
    }

    /// Inserts a point into curve `id` at `at` before point `index`. Returns "" or the reason.
    #[func]
    fn insert_land_curve_point(&mut self, id: GString, index: i64, at: Vector2) -> GString {
        let done = self
            .session
            .insert_land_curve_point(&id.to_string(), to_index(index), map(at));
        outcome(done.map(|_| ()))
    }

    /// Moves point `index` of curve `id` to map position `at`. Returns "" or the reason.
    #[func]
    fn move_land_curve_point(&mut self, id: GString, index: i64, at: Vector2) -> GString {
        outcome(
            self.session
                .move_land_curve_point(&id.to_string(), to_index(index), map(at)),
        )
    }

    /// Sets the height of point `index` of curve `id`, metres. Returns "" or the reason.
    #[func]
    fn set_land_curve_height(&mut self, id: GString, index: i64, height_m: f64) -> GString {
        outcome(
            self.session
                .set_land_curve_height(&id.to_string(), to_index(index), height_m),
        )
    }

    /// Removes point `index` of curve `id`. Returns "" or the reason.
    #[func]
    fn remove_land_curve_point(&mut self, id: GString, index: i64) -> GString {
        outcome(
            self.session
                .remove_land_curve_point(&id.to_string(), to_index(index)),
        )
    }

    /// Sets curve `id`'s flat top and falloff widths, metres. Returns "" or the reason.
    #[func]
    fn set_land_curve_shape(&mut self, id: GString, top_width_m: f64, falloff_m: f64) -> GString {
        outcome(
            self.session
                .set_land_curve_shape(&id.to_string(), top_width_m, falloff_m),
        )
    }

    /// Removes curve `id`. Returns "" or the reason.
    #[func]
    fn remove_land_curve(&mut self, id: GString) -> GString {
        outcome(self.session.remove_land_curve(&id.to_string()))
    }
}
