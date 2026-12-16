//! Sky and light as seen from `GDScript` (T-SKY): the settings and the light they give
//! as JSON text, and the edits. Like `lib.rs` this only converts types and runs inside
//! Godot, so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use crate::TrackSession;
use crate::glue::outcome;

/// Sky and light queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The sky settings and light as JSON: `{settings, rig, golden_hour_h, suggested_utc_offset_h}`.
    #[func]
    fn sky_json(&self) -> GString {
        GString::from(&self.session.sky_json())
    }

    /// Sets the sky settings from camelCase JSON. Returns "" or the reason.
    #[func]
    fn set_sky_json(&mut self, text: GString) -> GString {
        outcome(self.session.set_sky_json(&text.to_string()))
    }

    /// The settings JSON with weather preset `id` applied, or "" for an unknown preset.
    #[func]
    fn sky_with_weather_json(&self, id: GString) -> GString {
        let text = self.session.sky_with_weather_json(&id.to_string());
        GString::from(&text.unwrap_or_default())
    }

    /// The weather presets and control limits as JSON.
    #[func]
    fn sky_options_json() -> GString {
        GString::from(&crate::session::Session::sky_options_json())
    }
}
