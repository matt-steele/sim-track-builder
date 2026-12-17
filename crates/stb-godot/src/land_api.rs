//! Land terrain points as seen from `GDScript` (ground model, L 3/4): the points to
//! draw on the map, picking one, the Land terrain card's and inspector's edits, the
//! track's falloff settings (T-164), and
//! the core's limits for the controls (NFR-18). Like `lib.rs` this only converts types
//! and runs inside Godot, so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use stb_core::ground::{
    LandBlend, MAX_FALLOFF_WIDTH_M, MAX_GAP_FILL_M, MAX_MAX_SLOPE, MAX_RADIUS_M,
    MAX_TERRAIN_HEIGHT_M, MIN_FALLOFF_WIDTH_M, MIN_MAX_SLOPE, MIN_RADIUS_M, POINTED_RADIUS_M,
};

use crate::TrackSession;
use crate::glue::outcome;
use crate::session::LandPointView;

// Terrain curves have a bridge file of their own beside this one; it is declared here so
// `lib.rs` stays within its size limit.
#[path = "land_curve_api.rs"]
mod land_curve_api;
// Likewise the generated relief (T-042).
#[path = "relief_api.rs"]
mod relief_api;
// Likewise the imported real ground (T-058).
#[path = "ground_api.rs"]
mod ground_api;

/// A map position as the session takes it.
fn map(at: Vector2) -> [f64; 2] {
    [f64::from(at.x), f64::from(at.y)]
}

/// One point as `{id, number, at, height, radius, pointed}`.
fn point_dict(v: &LandPointView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&v.id));
    d.set("number", v.number as i64);
    d.set("at", Vector2::new(v.at[0], v.at[1]));
    d.set("height", v.height_m);
    d.set("radius", v.radius_m);
    d.set("pointed", v.pointed);
    d
}

/// Land terrain queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The smallest radius a terrain point may have, metres.
    #[func]
    fn land_min_radius() -> f64 {
        MIN_RADIUS_M
    }

    /// The radius under which a terrain point's bump is a pointed cone, metres.
    #[func]
    fn land_pointed_radius() -> f64 {
        POINTED_RADIUS_M
    }

    /// The largest radius a terrain point may have, metres.
    #[func]
    fn land_max_radius() -> f64 {
        MAX_RADIUS_M
    }

    /// The highest (and, negated, deepest) a terrain point may be, metres.
    #[func]
    fn land_max_height() -> f64 {
        MAX_TERRAIN_HEIGHT_M
    }

    /// The falloff settings' limits as `{min_width, max_width, min_slope, max_slope,
    /// max_gap}` (metres, and rise over run for the slopes).
    #[func]
    fn land_blend_limits() -> VarDictionary {
        let mut d = VarDictionary::new();
        d.set("min_width", MIN_FALLOFF_WIDTH_M);
        d.set("max_width", MAX_FALLOFF_WIDTH_M);
        d.set("min_slope", MIN_MAX_SLOPE);
        d.set("max_slope", MAX_MAX_SLOPE);
        d.set("max_gap", MAX_GAP_FILL_M);
        d
    }

    /// The track's falloff settings as `{width, max_slope, gap_fill}` (T-164).
    #[func]
    fn land_blend(&self) -> VarDictionary {
        let blend = self.session.land_blend();
        let mut d = VarDictionary::new();
        d.set("width", blend.width_m);
        d.set("max_slope", blend.max_slope);
        d.set("gap_fill", blend.gap_fill_m);
        d
    }

    /// Sets the track's falloff: width and widest graded gap in metres, steepest bank
    /// as rise over run. Returns "" or the reason.
    #[func]
    fn set_land_blend(&mut self, width_m: f64, max_slope: f64, gap_fill_m: f64) -> GString {
        outcome(self.session.set_land_blend(LandBlend {
            width_m,
            max_slope,
            gap_fill_m,
        }))
    }

    /// Every terrain point as `{id, number, at, height, radius}`, in the order added.
    #[func]
    fn land_points(&self) -> VarArray {
        let mut list = VarArray::new();
        for v in self.session.land_points() {
            list.push(&point_dict(&v).to_variant());
        }
        list
    }

    /// The id of the terrain point within `radius_m` of map position `at`, or "".
    #[func]
    fn land_point_at(&self, at: Vector2, radius_m: f64) -> GString {
        self.session
            .land_point_at(map(at), radius_m)
            .map_or_else(GString::new, |id| GString::from(&id))
    }

    /// Adds a terrain point at map position `at`; returns `{id, error}` (one is empty).
    #[func]
    fn add_land_point_at(&mut self, at: Vector2) -> VarDictionary {
        let (id, error) = match self.session.add_land_point_at(map(at)) {
            Ok(id) => (id, String::new()),
            Err(e) => (String::new(), e),
        };
        let mut d = VarDictionary::new();
        d.set("id", &GString::from(&id));
        d.set("error", &GString::from(&error));
        d
    }

    /// Moves terrain point `id` to map position `at`. Returns "" or the reason.
    #[func]
    fn move_land_point(&mut self, id: GString, at: Vector2) -> GString {
        outcome(self.session.move_land_point(&id.to_string(), map(at)))
    }

    /// Sets terrain point `id`'s height, metres. Returns "" or the reason.
    #[func]
    fn set_land_height(&mut self, id: GString, height_m: f64) -> GString {
        outcome(self.session.set_land_height(&id.to_string(), height_m))
    }

    /// Sets terrain point `id`'s radius, metres. Returns "" or the reason.
    #[func]
    fn set_land_radius(&mut self, id: GString, radius_m: f64) -> GString {
        outcome(self.session.set_land_radius(&id.to_string(), radius_m))
    }

    /// Removes terrain point `id`. Returns "" or the reason.
    #[func]
    fn remove_land_point(&mut self, id: GString) -> GString {
        outcome(self.session.remove_land_point(&id.to_string()))
    }
}
