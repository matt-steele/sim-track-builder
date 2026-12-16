//! Drivable off-track areas as seen from `GDScript` (ground model G 4/5): the areas
//! and handles the map draws, what the inspector shows about the selected handle,
//! and the map's and inspector's edits. Like `lib.rs` this only converts types and
//! runs inside Godot, so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;
use stb_core::ground::{MIN_CURVE_CLICKS, SurfaceKind};

use crate::TrackSession;
use crate::glue::{field_list, made, outcome, points, ray, to_json, to_vector3};
use crate::session::{AreaHandleInfo, AreaHandleView, AreaView, BAND_DEFAULTS};
use crate::terrain_api::arrays_dict;

/// A map position from Godot as the session's `[x, y]`.
fn map(at: Vector2) -> [f64; 2] {
    [f64::from(at.x), f64::from(at.y)]
}

/// One area as `{id, name, surface, layer, error, ring, outer, knots, corner, along_m}`.
fn view_dict(v: &AreaView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&v.id));
    d.set("name", &GString::from(&v.name));
    d.set("surface", v.surface);
    d.set("layer", i64::from(v.layer));
    d.set("error", &GString::from(&v.error));
    d.set("ring", &points(v.ring.clone()));
    d.set("outer", &points(v.outer.clone()));
    d.set("knots", &points(v.knots.clone()));
    d.set("corner", v.corner as i64);
    d.set("along_m", v.along_m);
    d
}

/// One handle as `{id, kind, at, height_offset_m}`.
fn handle_dict(h: &AreaHandleView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&h.id));
    d.set("kind", h.kind);
    d.set("at", Vector2::new(h.at[0], h.at[1]));
    d.set("height_offset_m", h.height_offset_m);
    d
}

/// A handle's inspector facts as a dictionary with the same keys as the fields of
/// `AreaHandleInfo`.
fn info_dict(i: &AreaHandleInfo) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("area", &GString::from(&i.area));
    d.set("area_name", &GString::from(&i.area_name));
    d.set("surface_label", i.surface_label);
    d.set("kind", i.kind);
    d.set("part", &GString::from(&i.part));
    d.set("side", i.side);
    d.set("element", &GString::from(&i.element));
    d.set("along_m", i.along_m);
    d.set("out_m", i.out_m);
    d.set("bank_deg", i.bank_deg);
    d.set("default_height_m", i.default_height_m);
    d.set("height_offset_m", i.height_offset_m);
    d.set("height_m", i.height_m);
    d
}

/// Drivable area queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The surfaces an area can be, in menu order, as `[{value, label}]`.
    #[func]
    fn runoff_surfaces() -> VarArray {
        let mut list = VarArray::new();
        for kind in SurfaceKind::ALL {
            let mut d = VarDictionary::new();
            d.set("value", kind.name());
            d.set("label", kind.label());
            list.push(&d.to_variant());
        }
        list
    }

    /// Every area, bottom of the stack first (see `view_dict`).
    #[func]
    fn runoff_views(&self) -> VarArray {
        let mut list = VarArray::new();
        for v in self.session.runoff_views() {
            list.push(&view_dict(&v).to_variant());
        }
        list
    }

    /// Every area's handles (see `handle_dict`).
    #[func]
    fn runoff_handles(&self) -> VarArray {
        let mut list = VarArray::new();
        for h in self.session.runoff_handles() {
            list.push(&handle_dict(&h).to_variant());
        }
        list
    }

    /// The id of the area handle nearest map position `at` within `radius_m`, or empty.
    #[func]
    fn runoff_handle_at(&self, at: Vector2, radius_m: f64) -> GString {
        let found = self.session.runoff_handle_at(map(at), radius_m);
        GString::from(&found.unwrap_or_default())
    }

    /// What the inspector shows about handle `id` (see `info_dict`); empty if unknown.
    #[func]
    fn runoff_handle_info(&self, id: GString) -> VarDictionary {
        self.session
            .runoff_handle_info(&id.to_string())
            .map_or_else(VarDictionary::new, |i| info_dict(&i))
    }

    /// Adds an area of `surface` where the map was clicked; returns `{id, error}`.
    #[func]
    fn add_runoff_area_at(&mut self, surface: GString, at: Vector2) -> VarDictionary {
        made(
            self.session
                .add_runoff_area_at(&surface.to_string(), map(at)),
        )
    }

    /// Replaces every area with the defaults at the corners. Returns "" or the reason.
    #[func]
    fn place_default_areas(&mut self) -> GString {
        outcome(self.session.place_default_areas().map(|_| ()))
    }

    /// The band tool's starting width and limits, as `{width_m, min_m, max_m, step_m, spacing_m}`.
    #[func]
    fn runoff_band_defaults() -> VarDictionary {
        let mut d = VarDictionary::new();
        d.set("width_m", BAND_DEFAULTS.width_m);
        d.set("min_m", BAND_DEFAULTS.min_m);
        d.set("max_m", BAND_DEFAULTS.max_m);
        d.set("step_m", BAND_DEFAULTS.step_m);
        d.set("spacing_m", BAND_DEFAULTS.spacing_m);
        d
    }

    /// Adds a band of `surface`, `width_m` wide, between map clicks `from` and `to`;
    /// returns `{id, error}`.
    #[func]
    fn add_runoff_band_at(
        &mut self,
        surface: GString,
        width_m: f64,
        from: Vector2,
        to: Vector2,
    ) -> VarDictionary {
        made(
            self.session
                .add_runoff_band_at(&surface.to_string(), width_m, (map(from), map(to))),
        )
    }

    /// The fewest clicks a drawn curve needs before Make can add it.
    #[func]
    fn runoff_curve_min_clicks() -> i64 {
        MIN_CURVE_CLICKS as i64
    }

    /// Adds an area of `surface` from the open `curve` drawn on the map, its ends joined
    /// to the nearest boundary; returns `{id, error}`.
    #[func]
    fn add_runoff_curve_at(
        &mut self,
        surface: GString,
        curve: PackedVector2Array,
    ) -> VarDictionary {
        let clicks: Vec<[f64; 2]> = curve.as_slice().iter().map(|&v| map(v)).collect();
        made(
            self.session
                .add_runoff_curve_at(&surface.to_string(), &clicks),
        )
    }

    /// Drops the boundary points area `id` does not need; returns `{removed, error}`.
    #[func]
    fn simplify_runoff_area(&mut self, id: GString) -> VarDictionary {
        let result = self.session.simplify_runoff_area(&id.to_string());
        let mut d = VarDictionary::new();
        d.set("removed", result.as_ref().map_or(0, |&n| n as i64));
        d.set("error", &outcome(result.map(|_| ())));
        d
    }

    /// Drags handle `id` to map position `at`; one drag is one undo step.
    #[func]
    fn move_runoff_handle(&mut self, id: GString, at: Vector2) -> GString {
        outcome(self.session.move_runoff_handle(&id.to_string(), map(at)))
    }

    /// Adds a point to area `area` where its boundary was clicked; returns `{id, error}`.
    #[func]
    fn add_runoff_point_at(&mut self, area: GString, at: Vector2) -> VarDictionary {
        made(self.session.add_runoff_point_at(&area.to_string(), map(at)))
    }

    /// Removes boundary point handle `id`.
    #[func]
    fn remove_runoff_handle(&mut self, id: GString) -> GString {
        outcome(self.session.remove_runoff_handle(&id.to_string()))
    }

    /// Removes area `id`.
    #[func]
    fn remove_runoff_area(&mut self, id: GString) -> GString {
        outcome(self.session.remove_runoff_area(&id.to_string()))
    }

    /// Renames area `id`.
    #[func]
    fn rename_runoff_area(&mut self, id: GString, name: GString) -> GString {
        outcome(
            self.session
                .rename_runoff_area(&id.to_string(), &name.to_string()),
        )
    }

    /// Moves area `id` one place up the stack (`up`) or down it.
    #[func]
    fn shift_runoff_layer(&mut self, id: GString, up: bool) -> GString {
        outcome(self.session.shift_runoff_layer(&id.to_string(), up))
    }

    /// Area `id`'s fields (field dictionaries, see `glue::field_dict`).
    #[func]
    fn runoff_area_fields(&self, id: GString) -> VarArray {
        field_list(&self.session.runoff_area_fields(&id.to_string()))
    }

    /// Point handle `id`'s fields.
    #[func]
    fn runoff_point_fields(&self, id: GString) -> VarArray {
        field_list(&self.session.runoff_point_fields(&id.to_string()))
    }

    /// Sets field `name` of area `id`.
    #[func]
    fn set_runoff_area_field(&mut self, id: GString, name: GString, value: Variant) -> GString {
        let result = to_json(&value).and_then(|v| {
            self.session
                .set_runoff_area_field(&id.to_string(), &name.to_string(), &v)
        });
        outcome(result)
    }

    /// Sets field `name` of point handle `id`.
    #[func]
    fn set_runoff_point_field(&mut self, id: GString, name: GString, value: Variant) -> GString {
        let result = to_json(&value).and_then(|v| {
            self.session
                .set_runoff_point_field(&id.to_string(), &name.to_string(), &v)
        });
        outcome(result)
    }

    /// The solved ground under the areas for the 3D preview, as `[{surface, mesh}]`;
    /// `mesh` holds the arrays the preview's mesh builder reads.
    #[func]
    fn runoff_meshes(&self) -> VarArray {
        let mut list = VarArray::new();
        for m in self.session.runoff_meshes() {
            let mut d = VarDictionary::new();
            d.set("surface", m.surface);
            d.set("mesh", &arrays_dict(&m.arrays));
            list.push(&d.to_variant());
        }
        list
    }

    /// A number that changes whenever `runoff_meshes` would return different meshes
    /// (T-162): the preview keeps the meshes it drew while this stays the same.
    #[func]
    fn runoff_ground_stamp(&self) -> i64 {
        i64::try_from(self.session.runoff_ground_stamp()).unwrap_or(i64::MAX)
    }

    /// Every boundary point at its final height, as `[{id, at, height_offset_m}]`.
    #[func]
    fn runoff_knobs(&self) -> VarArray {
        let mut list = VarArray::new();
        for k in self.session.runoff_knobs() {
            let mut d = VarDictionary::new();
            d.set("id", &GString::from(&k.id));
            d.set("at", to_vector3(k.at));
            d.set("height_offset_m", k.height_offset_m);
            list.push(&d.to_variant());
        }
        list
    }

    /// Grabs boundary point `id`'s knob with the camera ray. Returns "" or the reason.
    #[func]
    fn grab_runoff(&mut self, id: GString, origin: Vector3, direction: Vector3) -> GString {
        outcome(
            self.session
                .grab_runoff(&id.to_string(), &ray(origin, direction)),
        )
    }

    /// Raises or lowers the grabbed point along the camera ray; returns whether it changed.
    #[func]
    fn drag_runoff(&mut self, origin: Vector3, direction: Vector3) -> bool {
        self.session
            .drag_runoff(&ray(origin, direction))
            .unwrap_or(false)
    }

    /// Ends a height drag; false when none was in progress.
    #[func]
    fn end_runoff_drag(&mut self) -> bool {
        self.session.end_runoff_drag()
    }
}
