//! Profile slices as seen from `GDScript`: the slice bars and the cross-slope shading
//! on the map, the Road profile card's and inspector's edits, and the curve editor's
//! points. Like `lib.rs` this only converts types and runs inside Godot, so the
//! `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use stb_core::surface::{MAX_PROFILE_HEIGHT, MIN_POINT_SPACING_U};

use crate::TrackSession;
use crate::glue::outcome;
use crate::session::{PIVOT_NAMES, Session, SliceView};

/// A map position as the session takes it.
fn map(at: Vector2) -> [f64; 2] {
    [f64::from(at.x), f64::from(at.y)]
}

/// `[u, h]` pairs as a packed array of `Vector2(u, h)`.
fn pairs(list: Vec<[f64; 2]>) -> PackedVector2Array {
    list.into_iter()
        .map(|[u, h]| Vector2::new(u as f32, h as f32))
        .collect()
}

/// A count or index from `GDScript` (negative becomes 0 or an impossible index).
fn to_usize(value: i64) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

/// One slice as `{id, number, s, left, right, preset, pivot, element}`.
fn slice_dict(v: &SliceView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&v.id));
    d.set("number", v.number as i64);
    d.set("s", v.s);
    d.set("left", Vector2::new(v.left[0], v.left[1]));
    d.set("right", Vector2::new(v.right[0], v.right[1]));
    d.set("preset", &GString::from(v.preset));
    d.set("pivot", &GString::from(v.pivot));
    d.set("element", v.element as i64);
    d
}

/// Road profile queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// Preset ids, in the order the inspector lists them.
    #[func]
    fn profile_preset_ids() -> PackedStringArray {
        Session::profile_presets()
            .into_iter()
            .map(|(id, _)| GString::from(id))
            .collect()
    }

    /// Preset labels, matching `profile_preset_ids`.
    #[func]
    fn profile_preset_labels() -> PackedStringArray {
        Session::profile_presets()
            .into_iter()
            .map(|(_, label)| GString::from(label))
            .collect()
    }

    /// Pivot names, in the order the inspector lists them.
    #[func]
    fn profile_pivot_names() -> PackedStringArray {
        PIVOT_NAMES.into_iter().map(GString::from).collect()
    }

    /// The highest (and, negated, lowest) profile height, as a fraction of the half-width.
    #[func]
    fn max_profile_height() -> f64 {
        MAX_PROFILE_HEIGHT
    }

    /// The longest ramp "Apply to element" accepts, metres.
    #[func]
    fn max_profile_ramp() -> f64 {
        stb_core::editor::MAX_RAMP_M
    }

    /// The closest two profile points may sit across the road, in `u`.
    #[func]
    fn min_profile_spacing() -> f64 {
        MIN_POINT_SPACING_U
    }

    /// The slices in lap order, as dictionaries (see `slice_dict`).
    #[func]
    fn profile_slices(&self) -> VarArray {
        let mut list = VarArray::new();
        for v in self.session.profile_slices() {
            list.push(&slice_dict(&v).to_variant());
        }
        list
    }

    /// The slice whose bar is within `radius_m` of map position `at`, or "".
    #[func]
    fn profile_slice_at(&self, at: Vector2, radius_m: f64) -> GString {
        self.session
            .profile_slice_at(map(at), radius_m)
            .map_or_else(GString::new, |id| GString::from(&id))
    }

    /// Adds a slice where map position `at` is within `grace_m` of the road; returns
    /// its id, or "" off the road.
    #[func]
    fn add_profile_slice_at(&mut self, at: Vector2, grace_m: f64) -> GString {
        self.session
            .add_profile_slice_near(map(at), grace_m)
            .map_or_else(|_| GString::new(), |id| GString::from(&id))
    }

    /// Slides slice `id` to plan distance `s`. Returns "" or the reason.
    #[func]
    fn move_profile_slice_to_s(&mut self, id: GString, s: f64) -> GString {
        outcome(self.session.move_profile_slice_to_s(&id.to_string(), s))
    }

    /// Adds a slice `ahead_m` metres past slice `id` with the same cross-section;
    /// returns its id, or "" when refused.
    #[func]
    fn duplicate_profile_slice_ahead(&mut self, id: GString, ahead_m: f64) -> GString {
        self.session
            .duplicate_profile_slice_ahead(&id.to_string(), ahead_m)
            .map_or_else(|_| GString::new(), |new| GString::from(&new))
    }

    /// Holds `preset` over element `index` with a ramp of `ramp_m` metres either
    /// side. Returns "" or the reason.
    #[func]
    fn apply_profile_to_element(&mut self, index: i64, preset: GString, ramp_m: f64) -> GString {
        let at = usize::try_from(index).unwrap_or(usize::MAX);
        outcome(
            self.session
                .apply_profile_to_element(at, &preset.to_string(), ramp_m)
                .map(|_| ()),
        )
    }

    /// Banks corner `index` into its turn with a ramp of `ramp_m` metres either
    /// side. Returns "" or the reason.
    #[func]
    fn camber_corner(&mut self, index: i64, ramp_m: f64) -> GString {
        let at = usize::try_from(index).unwrap_or(usize::MAX);
        outcome(self.session.camber_corner(at, ramp_m).map(|_| ()))
    }

    /// Copies slice `id`'s cross-section for pasting. Returns "" or the reason.
    #[func]
    fn copy_profile_shape(&mut self, id: GString) -> GString {
        outcome(self.session.copy_profile_shape(&id.to_string()))
    }

    /// Whether a cross-section has been copied.
    #[func]
    fn has_profile_clipboard(&self) -> bool {
        self.session.has_profile_clipboard()
    }

    /// Gives slice `id` the copied cross-section. Returns "" or the reason.
    #[func]
    fn paste_profile_shape(&mut self, id: GString) -> GString {
        outcome(self.session.paste_profile_shape(&id.to_string()))
    }

    /// Slides slice `id` to the road under map position `at`. Returns "" or the reason.
    #[func]
    fn move_profile_slice(&mut self, id: GString, at: Vector2) -> GString {
        outcome(self.session.move_profile_slice_to(&id.to_string(), map(at)))
    }

    /// Removes slice `id`. Returns "" or the reason.
    #[func]
    fn remove_profile_slice(&mut self, id: GString) -> GString {
        outcome(self.session.remove_profile_slice(&id.to_string()))
    }

    /// The road's fall across at `count` steps round the lap: map points in `at`
    /// and the fall (positive falls right) in `fall`, as `{at, fall}`.
    #[func]
    fn profile_fall(&self, count: i64) -> VarDictionary {
        let samples = self.session.profile_fall(to_usize(count).min(1 << 16));
        let at: PackedVector2Array = samples
            .iter()
            .map(|f| Vector2::new(f.at[0], f.at[1]))
            .collect();
        let fall: PackedFloat64Array = samples.iter().map(|f| f.fall).collect();
        let mut d = VarDictionary::new();
        d.set("at", &at);
        d.set("fall", &fall);
        d
    }

    /// Gives slice `id` preset `preset`'s points. Returns "" or the reason.
    #[func]
    fn set_profile_preset(&mut self, id: GString, preset: GString) -> GString {
        outcome(
            self.session
                .set_profile_preset(&id.to_string(), &preset.to_string()),
        )
    }

    /// Pins slice `id` at `pivot`. Returns "" or the reason.
    #[func]
    fn set_profile_pivot(&mut self, id: GString, pivot: GString) -> GString {
        outcome(
            self.session
                .set_profile_pivot(&id.to_string(), &pivot.to_string()),
        )
    }

    /// The default profile's preset id, or "" if it matches none.
    #[func]
    fn default_profile(&self) -> GString {
        GString::from(self.session.default_profile())
    }

    /// Sets the default profile to preset `preset`. Returns "" or the reason.
    #[func]
    fn set_default_profile(&mut self, preset: GString) -> GString {
        outcome(self.session.set_default_profile(&preset.to_string()))
    }

    /// Slice `id`'s points as `Vector2(u, h)`, heights from the pivot.
    #[func]
    fn profile_points(&self, id: GString) -> PackedVector2Array {
        pairs(self.session.profile_points(&id.to_string()))
    }

    /// Slice `id`'s curve at `count` steps across the road, as `Vector2(u, h)`.
    #[func]
    fn profile_curve(&self, id: GString, count: i64) -> PackedVector2Array {
        pairs(
            self.session
                .profile_curve(&id.to_string(), to_usize(count).min(1 << 12)),
        )
    }

    /// Moves point `index` of slice `id` to `u`, `h` (from the pivot). Returns "" or the reason.
    #[func]
    fn set_profile_point(&mut self, id: GString, index: i64, u: f64, h: f64) -> GString {
        outcome(
            self.session
                .set_profile_point(&id.to_string(), to_usize(index), u, h),
        )
    }

    /// Adds a point to slice `id` at `u`; returns its index, or -1 if refused.
    #[func]
    fn add_profile_point(&mut self, id: GString, u: f64) -> i64 {
        self.session
            .add_profile_point(&id.to_string(), u)
            .map_or(-1, |i| i as i64)
    }

    /// Removes point `index` of slice `id`. Returns "" or the reason.
    #[func]
    fn remove_profile_point(&mut self, id: GString, index: i64) -> GString {
        outcome(
            self.session
                .remove_profile_point(&id.to_string(), to_usize(index)),
        )
    }
}
