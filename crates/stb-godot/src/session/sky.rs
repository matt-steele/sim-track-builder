//! The sky and light settings as the UI sees and edits them (T-SKY): the settings and
//! the light they give as JSON text, which `GDScript` reads with `JSON.parse_string`,
//! so the UI never repeats the core's names or ranges (NFR-18).

use serde_json::{Value, json};
use stb_core::sky::{
    HOURS_PER_DAY, HdriSky, MAX_LATITUDE_DEG, MAX_LONGITUDE_DEG, MAX_NORTH_DEG, MAX_UTC_OFFSET_H,
    MAX_YEAR, MIN_UTC_OFFSET_H, MIN_YEAR, SkySettings, Weather, suggested_utc_offset,
};

use super::{Session, describe_error};

/// Value of `golden_hour_h` when there is no golden hour that day (polar day or night).
pub const NO_GOLDEN_HOUR: f64 = -1.0;

impl Session {
    /// The sky settings and the light they give as JSON: `{settings, rig, golden_hour_h,
    /// suggested_utc_offset_h}`. `settings` is the save form (camelCase).
    #[must_use]
    pub fn sky_json(&self) -> String {
        let sky = self.editor.document().sky();
        let longitude = sky.place().longitude_deg;
        json!({
            "settings": sky,
            "rig": sky.rig(),
            "golden_hour_h": sky.golden_hour_h().unwrap_or(NO_GOLDEN_HOUR),
            "suggested_utc_offset_h": suggested_utc_offset(longitude),
        })
        .to_string()
    }

    /// Replaces the sky settings with the camelCase JSON `text`. One slider drag is
    /// one undo step.
    ///
    /// # Errors
    /// Text that is not settings, or a value out of range, as text; nothing changes then.
    pub fn set_sky_json(&mut self, text: &str) -> Result<(), String> {
        let sky: SkySettings = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let now = self.now();
        self.editor.set_sky(sky, now).map_err(describe_error)
    }

    /// The sky settings with weather preset `id` applied (its cloud cover and haze), as JSON.
    ///
    /// # Errors
    /// An unknown preset id, as text.
    pub fn sky_with_weather_json(&self, id: &str) -> Result<String, String> {
        let weather = Weather::from_id(id).ok_or_else(|| format!("there is no weather `{id}`"))?;
        let sky = self.editor.document().sky().with_weather(weather);
        Ok(json!(sky).to_string())
    }

    /// The weather presets and the bundled photographic skies, each as `[{id, label}]`
    /// JSON, and the limits the controls use: `{weathers, hdris, hours, min_utc_offset_h, max_utc_offset_h, max_north_deg, max_latitude_deg,
    /// max_longitude_deg, min_year, max_year}`.
    #[must_use]
    pub fn sky_options_json() -> String {
        let weathers: Vec<Value> = Weather::ALL
            .iter()
            .map(|w| json!({"id": w.id(), "label": w.label()}))
            .collect();
        let hdris: Vec<Value> = HdriSky::ALL
            .iter()
            .map(|s| json!({"id": s.id(), "label": s.label()}))
            .collect();
        json!({
            "weathers": weathers,
            "hdris": hdris,
            "hours": HOURS_PER_DAY,
            "min_utc_offset_h": MIN_UTC_OFFSET_H,
            "max_utc_offset_h": MAX_UTC_OFFSET_H,
            "max_north_deg": MAX_NORTH_DEG,
            "max_latitude_deg": MAX_LATITUDE_DEG,
            "max_longitude_deg": MAX_LONGITUDE_DEG,
            "min_year": MIN_YEAR,
            "max_year": MAX_YEAR,
        })
        .to_string()
    }
}

#[cfg(test)]
mod tests;
