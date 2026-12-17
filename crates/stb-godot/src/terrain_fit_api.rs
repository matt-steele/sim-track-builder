//! Fitting the road to the terrain as seen from `GDScript` (T-229): the Land terrain
//! card's Fit to terrain section, the land's default hold and falloff, and the core's
//! limits and defaults for the boxes (NFR-18). Like `lib.rs` this only converts types
//! and runs inside Godot, so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use stb_core::terrain::{MAX_SHAPE_M, SeamShape};
use stb_core::terrain_fit::{FitSpec, MAX_BAND_M, MAX_GRADE_LIMIT, REPORT_GRADE};

use crate::TrackSession;
use crate::glue::outcome;

/// `shape` as `{hold, falloff}` in metres.
fn shape_dict(shape: &SeamShape) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("hold", shape.hold_m);
    d.set("falloff", shape.falloff_m);
    d
}

/// Fit to terrain queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The fit boxes' limits as `{max_band, max_grade, max_shape, report_grade}` (metres, rise
    /// over run, metres, and the grade above which the fit reports steep stretches), plus `defaults`: `{band, grade, hold, falloff}`.
    #[func]
    fn fit_limits() -> VarDictionary {
        let spec = FitSpec::default();
        let shape = SeamShape::default();
        let mut defaults = VarDictionary::new();
        defaults.set("band", spec.band_m);
        defaults.set("grade", spec.max_grade);
        defaults.set("hold", shape.hold_m);
        defaults.set("falloff", shape.falloff_m);
        let mut d = VarDictionary::new();
        d.set("max_band", MAX_BAND_M);
        d.set("max_grade", MAX_GRADE_LIMIT);
        d.set("max_shape", MAX_SHAPE_M);
        d.set("report_grade", REPORT_GRADE);
        d.set("defaults", &defaults);
        d
    }

    /// The land's default hold and falloff as `{on, hold, falloff}`; when it is off, the
    /// distances are the defaults.
    #[func]
    fn land_shape(&self) -> VarDictionary {
        let shape = self.session.land_shape();
        let mut d = shape_dict(&shape.unwrap_or_default());
        d.set("on", shape.is_some());
        d
    }

    /// Changes the land's default hold and falloff (metres) while it is on. Returns ""
    /// or the reason.
    #[func]
    fn set_land_shape(&mut self, hold_m: f64, falloff_m: f64) -> GString {
        outcome(
            self.session
                .set_land_shape(Some(SeamShape { hold_m, falloff_m })),
        )
    }

    /// Goes back to the plain falloff settings. Returns "" or the reason.
    #[func]
    fn clear_land_shape(&mut self) -> GString {
        outcome(self.session.set_land_shape(None))
    }

    /// Fits the road to the terrain: `band_m` and `grade` (rise over run) for the road,
    /// `hold_m` and `falloff_m` for the land. Returns `{error, created, manual}`: `error` is
    /// "" on success, `created` the markers made and `manual` the user's own markers
    /// worked round (dropped, with `replace_all`); `steep` stretches of the fitted road are
    /// steeper than the validator allows, the first from `steep_start` metres, the worst at
    /// `steep_grade` (rise over run).
    #[func]
    fn fit_to_terrain(
        &mut self,
        band_m: f64,
        grade: f64,
        hold_m: f64,
        falloff_m: f64,
        replace_all: bool,
    ) -> VarDictionary {
        let spec = FitSpec {
            band_m,
            max_grade: grade,
            ..FitSpec::default()
        };
        let shape = SeamShape { hold_m, falloff_m };
        let mut d = VarDictionary::new();
        match self.session.fit_to_terrain(&spec, shape, replace_all) {
            Ok(report) => {
                d.set("error", &GString::new());
                d.set("created", i64::try_from(report.created).unwrap_or(i64::MAX));
                d.set("manual", i64::try_from(report.manual).unwrap_or(i64::MAX));
                d.set("steep", i64::try_from(report.steep).unwrap_or(i64::MAX));
                d.set("steep_start", report.steep_start_m);
                d.set("steep_grade", report.steep_grade);
            }
            Err(message) => {
                d.set("error", &GString::from(&message));
                d.set("created", 0_i64);
                d.set("manual", 0_i64);
                d.set("steep", 0_i64);
                d.set("steep_start", 0.0);
                d.set("steep_grade", 0.0);
            }
        }
        d
    }

    /// Gives elevation point `id` its own hold and falloff (metres), or with `own` false
    /// back to the land's default. Returns "" or the reason.
    #[func]
    fn set_elevation_shape(
        &mut self,
        id: GString,
        own: bool,
        hold_m: f64,
        falloff_m: f64,
    ) -> GString {
        let (hold, falloff) = if own {
            (Some(hold_m), Some(falloff_m))
        } else {
            (None, None)
        };
        outcome(
            self.session
                .set_elevation_shape(&id.to_string(), hold, falloff),
        )
    }
}
