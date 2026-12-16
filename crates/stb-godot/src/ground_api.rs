//! Imported real ground as seen from `GDScript` (T-058): importing a GeoTIFF from disk,
//! the Land terrain card's summary and alignment edits, the core's limits for its controls
//! (NFR-18), and the shaded picture the map draws. Like `lib.rs` this only converts types
//! and runs inside Godot, so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use stb_core::dem::MAX_PLAUSIBLE_HEIGHT_M;
use stb_core::ground::MAX_SHIFT_M;

use crate::TrackSession;
use crate::glue::outcome;
use crate::session::GroundView;

/// A map rectangle `[west, north, east, south]` as a Godot rectangle in map units.
fn rect2(rect: [f64; 4]) -> Rect2 {
    Rect2::new(
        Vector2::new(rect[0] as f32, rect[1] as f32),
        Vector2::new((rect[2] - rect[0]) as f32, (rect[3] - rect[1]) as f32),
    )
}

/// `view` as `{source, datum, shift_east, shift_north, spacing, cols, rows, low, high, rect}`.
fn ground_dict(view: &GroundView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("source", view.source.as_str());
    d.set("datum", view.datum_m);
    d.set("shift_east", view.shift[0]);
    d.set("shift_north", view.shift[1]);
    d.set("spacing", view.spacing_m);
    d.set("cols", view.size[0] as i64);
    d.set("rows", view.size[1] as i64);
    d.set("low", view.range_m[0]);
    d.set("high", view.range_m[1]);
    d.set("rect", rect2(view.rect));
    d
}

/// Imported ground queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The alignment controls' limits as `{max_shift, max_datum}`, metres.
    #[func]
    fn ground_import_limits() -> VarDictionary {
        let mut d = VarDictionary::new();
        d.set("max_shift", MAX_SHIFT_M);
        d.set("max_datum", MAX_PLAUSIBLE_HEIGHT_M);
        d
    }

    /// The imported ground's summary (see `ground_dict`), or an empty dictionary.
    #[func]
    fn imported_ground(&self) -> VarDictionary {
        self.session
            .imported_ground()
            .map_or_else(VarDictionary::new, |v| ground_dict(&v))
    }

    /// The map's shaded picture as `{width, height, rgba}`, or an empty dictionary.
    #[func]
    fn imported_ground_shade(&self) -> VarDictionary {
        let mut d = VarDictionary::new();
        if let Some(shade) = self.session.imported_ground_shade() {
            d.set("width", shade.width as i64);
            d.set("height", shade.height as i64);
            d.set("rgba", &PackedByteArray::from(shade.rgba.as_slice()));
        }
        d
    }

    /// Imports the GeoTIFF at `path`. Returns `{error}` with the reason, or `{error: "",
    /// covered, file_spacing, spacing, datum}` (a share and metres).
    #[func]
    fn import_ground(&mut self, path: GString) -> VarDictionary {
        let mut d = VarDictionary::new();
        match self.session.import_ground(&path.to_string()) {
            Ok(report) => {
                d.set("error", "");
                d.set("covered", report.covered);
                d.set("file_spacing", report.file_spacing_m);
                d.set("spacing", report.spacing_m);
                d.set("datum", report.datum_m);
            }
            Err(message) => d.set("error", message.as_str()),
        }
        d
    }

    /// Sets the base height and the shift east and north, metres. Returns "" or the reason.
    #[func]
    fn align_imported_ground(&mut self, datum_m: f64, east_m: f64, north_m: f64) -> GString {
        outcome(
            self.session
                .align_imported_ground(datum_m, [east_m, north_m]),
        )
    }

    /// Removes the imported ground. Returns "" or the reason.
    #[func]
    fn remove_imported_ground(&mut self) -> GString {
        outcome(self.session.remove_imported_ground())
    }
}
