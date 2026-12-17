//! Kerbs as seen from `GDScript` (T-020): the kerbs to draw on the map, picking one,
//! the Kerbs card's and inspector's edits, and the core's limits and profile names for
//! the controls (NFR-18). Like `lib.rs` this only converts types and runs inside Godot,
//! so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use stb_core::kerb::{
    KerbProfile, MAX_BAND_M, MAX_COLOURS, MAX_HEIGHT_M, MAX_PROFILE_POINTS, MAX_RIB_HEIGHT_M,
    MAX_RIB_SPACING_M, MAX_RIB_WIDTH_M, MAX_WIDTH_M, MIN_BAND_M, MIN_COLOURS, MIN_RIB_HEIGHT_M,
    MIN_RIB_SPACING_M, MIN_RIB_WIDTH_M, MIN_WIDTH_M, Ribs,
};

use crate::TrackSession;
use crate::glue::{outcome, points};
use crate::session::KerbView;

/// A map position as the session takes it.
fn map(at: Vector2) -> [f64; 2] {
    [f64::from(at.x), f64::from(at.y)]
}

/// One kerb as `{id, number, element, side, profile, width, height, length, inner, outer}`.
fn kerb_dict(v: &KerbView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&v.id));
    d.set("number", v.number as i64);
    d.set("element", v.element as i64);
    d.set("side", &GString::from(v.side));
    d.set("profile", &GString::from(v.profile));
    d.set("width", v.width_m);
    d.set("height", v.height_m);
    d.set("length", v.length_m);
    d.set("points", &points(v.points.clone()));
    d.set("ribbed", v.ribs.is_some());
    // The ribs it has, or the defaults a new rib set starts from.
    let [height, width, spacing] = v.ribs.unwrap_or_else(|| {
        [
            Ribs::default().height_m,
            Ribs::default().width_m,
            Ribs::default().spacing_m,
        ]
    });
    d.set("rib_height", height);
    d.set("rib_width", width);
    d.set("rib_spacing", spacing);
    d.set("colours", &colour_array(&v.colours));
    d.set("band", v.band_m);
    d.set("custom_colours", v.custom_colours);
    d.set("inner", &points(v.inner.clone()));
    d.set("outer", &points(v.outer.clone()));
    d
}

/// `colours` as Godot colours.
fn colour_array(colours: &[[u8; 3]]) -> PackedColorArray {
    colours
        .iter()
        .map(|&[r, g, b]| Color::from_rgba8(r, g, b, 255))
        .collect()
}

/// A Godot colour as bytes.
fn colour_bytes(c: Color) -> [u8; 3] {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    [byte(c.r), byte(c.g), byte(c.b)]
}

/// The limits of the rib and colour controls, as `{rib_height: [min, max], ...}`.
fn limits_dict() -> VarDictionary {
    let mut d = VarDictionary::new();
    let range = |low: f64, high: f64| Vector2::new(low as f32, high as f32);
    d.set("rib_height", range(MIN_RIB_HEIGHT_M, MAX_RIB_HEIGHT_M));
    d.set("rib_width", range(MIN_RIB_WIDTH_M, MAX_RIB_WIDTH_M));
    d.set("rib_spacing", range(MIN_RIB_SPACING_M, MAX_RIB_SPACING_M));
    d.set("band", range(MIN_BAND_M, MAX_BAND_M));
    d.set("colours", range(MIN_COLOURS as f64, MAX_COLOURS as f64));
    d.set("points", MAX_PROFILE_POINTS as i64);
    d
}

/// Kerb queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The narrowest a kerb may be, metres.
    #[func]
    fn kerb_min_width() -> f64 {
        MIN_WIDTH_M
    }

    /// The widest a kerb may be, metres.
    #[func]
    fn kerb_max_width() -> f64 {
        MAX_WIDTH_M
    }

    /// The highest a kerb may rise, metres.
    #[func]
    fn kerb_max_height() -> f64 {
        MAX_HEIGHT_M
    }

    /// The limits of the rib and colour controls (NFR-18): ranges as `Vector2(min, max)`
    /// under `rib_height`, `rib_width`, `rib_spacing`, `band` and `colours`, and the most
    /// profile points under `points`.
    #[func]
    fn kerb_limits() -> VarDictionary {
        limits_dict()
    }

    /// The profiles' save names, in the order the inspector lists them.
    #[func]
    fn kerb_profiles() -> PackedStringArray {
        KerbProfile::ALL
            .iter()
            .map(|p| GString::from(p.name()))
            .collect()
    }

    /// The profiles' labels, matching `kerb_profiles`.
    #[func]
    fn kerb_profile_labels() -> PackedStringArray {
        KerbProfile::ALL
            .iter()
            .map(|p| GString::from(p.label()))
            .collect()
    }

    /// Every kerb as a dictionary (see `kerb_dict`), in the order added.
    #[func]
    fn kerbs(&self) -> VarArray {
        let mut list = VarArray::new();
        for v in self.session.kerb_views() {
            list.push(&kerb_dict(&v).to_variant());
        }
        list
    }

    /// The id of the kerb within `reach_m` of map position `at`, or "".
    #[func]
    fn kerb_at(&self, at: Vector2, reach_m: f64) -> GString {
        self.session
            .kerb_at(map(at), reach_m)
            .map_or_else(GString::new, |id| GString::from(&id))
    }

    /// Replaces every kerb with the defaults at the corners. Returns "" or the reason.
    #[func]
    fn place_default_kerbs(&mut self) -> GString {
        outcome(self.session.place_default_kerbs().map(|_| ()))
    }

    /// Adds a kerb at map position `at`; returns `{id, error}` (one is empty).
    #[func]
    fn add_kerb_at(&mut self, at: Vector2) -> VarDictionary {
        let (id, error) = match self.session.add_kerb_at(map(at)) {
            Ok(id) => (id, String::new()),
            Err(e) => (String::new(), e),
        };
        let mut d = VarDictionary::new();
        d.set("id", &GString::from(&id));
        d.set("error", &GString::from(&error));
        d
    }

    /// Drags kerb `id`'s start (`at_start`) or end to map position `at`. Returns "" or the reason.
    #[func]
    fn move_kerb_end(&mut self, id: GString, at_start: bool, at: Vector2) -> GString {
        outcome(
            self.session
                .move_kerb_end(&id.to_string(), at_start, map(at)),
        )
    }

    /// Sets kerb `id`'s width, metres. Returns "" or the reason.
    #[func]
    fn set_kerb_width(&mut self, id: GString, width_m: f64) -> GString {
        outcome(self.session.set_kerb_width(&id.to_string(), width_m))
    }

    /// Sets kerb `id`'s height, metres. Returns "" or the reason.
    #[func]
    fn set_kerb_height(&mut self, id: GString, height_m: f64) -> GString {
        outcome(self.session.set_kerb_height(&id.to_string(), height_m))
    }

    /// Sets kerb `id`'s profile by save name. Returns "" or the reason.
    #[func]
    fn set_kerb_profile(&mut self, id: GString, name: GString) -> GString {
        outcome(
            self.session
                .set_kerb_profile(&id.to_string(), &name.to_string()),
        )
    }

    /// Sets the points of kerb `id`'s profile, `(across, rise)` each, 0 to 1. Returns "" or
    /// the reason.
    #[func]
    fn set_kerb_points(&mut self, id: GString, at: PackedVector2Array) -> GString {
        let list: Vec<[f64; 2]> = at
            .as_slice()
            .iter()
            .map(|p| [f64::from(p.x), f64::from(p.y)])
            .collect();
        outcome(self.session.set_kerb_points(&id.to_string(), &list))
    }

    /// Gives kerb `id` ribs of the given height, width and spacing (metres), or none when
    /// `ribbed` is false. Returns "" or the reason.
    #[func]
    fn set_kerb_ribs(
        &mut self,
        id: GString,
        ribbed: bool,
        height: f64,
        width: f64,
        spacing: f64,
    ) -> GString {
        let ribs = ribbed.then_some([height, width, spacing]);
        outcome(self.session.set_kerb_ribs(&id.to_string(), ribs))
    }

    /// Gives kerb `id` its own repeating colours and band length (metres); an empty
    /// colour list puts the red and white default back. Returns "" or the reason.
    #[func]
    fn set_kerb_colours(&mut self, id: GString, colours: PackedColorArray, band: f64) -> GString {
        let own = (!colours.is_empty()).then(|| {
            (
                colours
                    .as_slice()
                    .iter()
                    .map(|c| colour_bytes(*c))
                    .collect(),
                band,
            )
        });
        outcome(self.session.set_kerb_colours(&id.to_string(), own))
    }

    /// Moves kerb `id` to the `left` or `right` edge. Returns "" or the reason.
    #[func]
    fn set_kerb_side(&mut self, id: GString, name: GString) -> GString {
        outcome(
            self.session
                .set_kerb_side(&id.to_string(), &name.to_string()),
        )
    }

    /// Removes kerb `id`. Returns "" or the reason.
    #[func]
    fn remove_kerb(&mut self, id: GString) -> GString {
        outcome(self.session.remove_kerb(&id.to_string()))
    }
}
