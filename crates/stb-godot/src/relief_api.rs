//! Generated relief as seen from `GDScript` (T-042): the track's relief settings, the
//! Land terrain card's edits, and the core's limits and defaults for the controls
//! (NFR-18). Like `lib.rs` this only converts types and runs inside Godot, so the
//! `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use stb_core::ground::{
    MAX_FEATURE_M, MAX_RELIEF_HEIGHT_M, MAX_ROUGHNESS, MAX_SEED, MIN_FEATURE_M,
    MIN_RELIEF_HEIGHT_M, MIN_ROUGHNESS, Relief,
};

use crate::TrackSession;
use crate::glue::outcome;

/// `relief`'s settings as `{seed, height, feature, roughness}`.
fn relief_dict(relief: &Relief) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("seed", i64::from(relief.seed));
    d.set("height", relief.height_m);
    d.set("feature", relief.feature_m);
    d.set("roughness", relief.roughness);
    d
}

/// Generated relief queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The relief controls' limits as `{min_height, max_height, min_feature,
    /// max_feature, min_roughness, max_roughness, max_seed}` (metres for heights and
    /// sizes), plus `defaults`, the settings relief starts with when turned on.
    #[func]
    fn relief_limits() -> VarDictionary {
        let mut d = VarDictionary::new();
        d.set("min_height", MIN_RELIEF_HEIGHT_M);
        d.set("max_height", MAX_RELIEF_HEIGHT_M);
        d.set("min_feature", MIN_FEATURE_M);
        d.set("max_feature", MAX_FEATURE_M);
        d.set("min_roughness", MIN_ROUGHNESS);
        d.set("max_roughness", MAX_ROUGHNESS);
        d.set("max_seed", i64::from(MAX_SEED));
        d.set("defaults", &relief_dict(&Relief::default()));
        d
    }

    /// The track's relief as `{on, seed, height, feature, roughness}`; when it is off,
    /// the settings are the defaults.
    #[func]
    fn relief(&self) -> VarDictionary {
        let relief = self.session.relief();
        let mut d = relief_dict(&relief.unwrap_or_default());
        d.set("on", relief.is_some());
        d
    }

    /// Turns the relief on with these settings (heights and sizes in metres), changes
    /// them, or turns it off (`on` false; the settings are then ignored). Returns ""
    /// or the reason.
    #[func]
    fn set_relief(
        &mut self,
        on: bool,
        seed: i64,
        height_m: f64,
        feature_m: f64,
        roughness: f64,
    ) -> GString {
        // A seed outside u32 can never pass the core's check, so it is refused here.
        let Ok(seed) = u32::try_from(seed) else {
            return GString::from(&format!("the seed must be between 0 and {MAX_SEED}"));
        };
        let relief = on.then_some(Relief {
            seed,
            height_m,
            feature_m,
            roughness,
        });
        outcome(self.session.set_relief(relief))
    }
}
