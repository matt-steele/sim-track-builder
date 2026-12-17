//! Elevation points as seen from `GDScript` (T-018): the points the 3D preview
//! draws as knobs and chevrons, the long-section strip, and the Elevation card's
//! and the knobs' edits. Like `lib.rs` this only converts types and runs inside
//! Godot, so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use stb_core::editor::MAX_ELEVATION_M;

use crate::TrackSession;
use crate::glue::{from_vector3, outcome, ray, to_vector3};
use crate::session::ElevationView;

/// One point as `{id, s, left, right, centre, heading, left_m, right_m, linked,
/// grade_in, grade_out, own_shape, hold, falloff}`; positions are world `Vector3`s. `hold` and
/// `falloff` are the point's own distances in metres, or -1 when it uses the land's default.
fn view_dict(v: &ElevationView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&v.id));
    d.set("s", v.s);
    d.set("left", to_vector3(v.left));
    d.set("right", to_vector3(v.right));
    d.set("centre", to_vector3(v.centre));
    d.set("heading", to_vector3(v.heading));
    d.set("left_m", v.left_m);
    d.set("right_m", v.right_m);
    d.set("linked", v.linked);
    d.set("grade_in", v.grade_in);
    d.set("grade_out", v.grade_out);
    d.set("own_shape", v.hold_m.is_some() || v.falloff_m.is_some());
    d.set("hold", v.hold_m.unwrap_or(-1.0));
    d.set("falloff", v.falloff_m.unwrap_or(-1.0));
    d
}

/// Elevation queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The highest (and, negated, lowest) height a point may take, metres.
    #[func]
    fn max_elevation_m() -> f64 {
        MAX_ELEVATION_M
    }

    /// The elevation points in lap order, as dictionaries (see `view_dict`).
    #[func]
    fn elevation_points(&self) -> VarArray {
        let mut list = VarArray::new();
        for v in self.session.elevation_points() {
            list.push(&view_dict(&v).to_variant());
        }
        list
    }

    /// Adds a point on the road under world point `at`; returns its id, or "" off the road.
    #[func]
    fn add_elevation_at(&mut self, at: Vector3) -> GString {
        self.session
            .add_elevation_at(from_vector3(at))
            .map_or_else(|_| GString::new(), |id| GString::from(&id))
    }

    /// Where the camera ray meets the road, as `{hit, at}`: `hit` is false when it
    /// points off the road.
    #[func]
    fn road_hit(&self, origin: Vector3, direction: Vector3) -> VarDictionary {
        let found = self.session.road_hit(&ray(origin, direction));
        let mut d = VarDictionary::new();
        d.set("hit", found.is_some());
        d.set("at", found.map_or(Vector3::ZERO, to_vector3));
        d
    }

    /// Sets a height of point `id`; `edge` is "both", "left" or "right". Returns "" or the reason.
    #[func]
    fn set_elevation_height(&mut self, id: GString, edge: GString, height_m: f64) -> GString {
        outcome(
            self.session
                .set_elevation_height(&id.to_string(), &edge.to_string(), height_m),
        )
    }

    /// Links or splits point `id`'s edges. Returns "" or the reason.
    #[func]
    fn set_elevation_linked(&mut self, id: GString, linked: bool) -> GString {
        outcome(self.session.set_elevation_linked(&id.to_string(), linked))
    }

    /// Removes point `id`. Returns "" or the reason.
    #[func]
    fn remove_elevation(&mut self, id: GString) -> GString {
        outcome(self.session.remove_elevation(&id.to_string()))
    }

    /// The road's centre heights at `count` even steps, as `Vector2(distance, height)`.
    #[func]
    fn long_section(&self, count: i64) -> PackedVector2Array {
        let count = usize::try_from(count).unwrap_or(0);
        self.session
            .long_section(count)
            .into_iter()
            .map(|[s, h]| Vector2::new(s as f32, h as f32))
            .collect()
    }

    /// Grabs `part` ("left", "right", "both" or "slide") of point `id` with the camera
    /// ray. Returns "" or the reason it could not.
    #[func]
    fn grab_elevation(
        &mut self,
        id: GString,
        part: GString,
        origin: Vector3,
        direction: Vector3,
    ) -> GString {
        let r = ray(origin, direction);
        outcome(
            self.session
                .grab_elevation(&id.to_string(), &part.to_string(), &r),
        )
    }

    /// Drags the grabbed point along the camera ray; returns whether the track changed.
    #[func]
    fn drag_elevation(&mut self, origin: Vector3, direction: Vector3) -> bool {
        self.session
            .drag_elevation(&ray(origin, direction))
            .unwrap_or(false)
    }

    /// Ends an elevation drag; false when none was in progress.
    #[func]
    fn end_elevation_drag(&mut self) -> bool {
        self.session.end_elevation_drag()
    }
}
