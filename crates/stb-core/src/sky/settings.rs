//! The sky and light settings saved with a track: where and when it is, and the
//! weather. The preview lights the track from them, and the export writes the sun and
//! the place for AC (see [`ac_sun`](super::ac_sun)).

use serde::{Deserialize, Serialize};

use super::hdri::HdriSky;
use super::place::{CivilDate, GeoPoint};
use super::rig::{LightRig, light_rig};
use super::solar::{SunPosition, sun_position, time_at_elevation};
use super::weather::Weather;

/// Hours in a day: the clock time runs from 0 to this.
pub const HOURS_PER_DAY: f64 = 24.0;
/// Furthest west and east a time zone sits from UTC, hours.
pub const MIN_UTC_OFFSET_H: f64 = -12.0;
/// See [`MIN_UTC_OFFSET_H`].
pub const MAX_UTC_OFFSET_H: f64 = 14.0;
/// Most that true north may be turned from the plan's north, degrees either way.
pub const MAX_NORTH_DEG: f64 = 180.0;
/// Degrees of longitude per hour of time zone.
const DEGREES_PER_HOUR: f64 = 15.0;
/// The place used for the sun until the user sets one: a mid-latitude spot on the
/// Greenwich meridian, so clock time is solar time.
pub const DEFAULT_PLACE: GeoPoint = GeoPoint {
    latitude_deg: 45.0,
    longitude_deg: 0.0,
};
/// The date a new track starts on: a midsummer race day in the north.
pub const DEFAULT_DATE: CivilDate = CivilDate {
    year: 2026,
    month: 6,
    day: 21,
};
/// The clock time a new track starts at: mid-afternoon, hours.
pub const DEFAULT_TIME_H: f64 = 14.0;
/// The sun's height for "golden hour", degrees: low, warm light before sunset.
pub const GOLDEN_HOUR_ELEVATION_DEG: f64 = 6.0;

/// Where and when the track is, and its weather. Field names are camelCase in a save.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SkySettings {
    /// The track's place on the earth; `None` until the user sets it (the sun then
    /// uses [`DEFAULT_PLACE`] and the export writes no geotags).
    pub location: Option<GeoPoint>,
    /// How far true north is turned clockwise from the plan's north (up on the map),
    /// degrees; 0 when the map was drawn north up.
    pub north_deg: f64,
    /// The day.
    pub date: CivilDate,
    /// Local clock time, hours after midnight.
    pub time_h: f64,
    /// The local time zone, hours ahead of UTC (negative to the west).
    pub utc_offset_h: f64,
    /// The preset last chosen; the cover and haze start from it.
    pub weather: Weather,
    /// Share of the sky covered by cloud, 0 to 1.
    pub cloud_cover: f64,
    /// How hazy the air is, 0 to 1.
    pub haze: f64,
    /// A bundled photographic sky drawn instead of the procedural one; it sets the
    /// sun's height and the cloud cover itself. `None` for the procedural sky.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hdri: Option<HdriSky>,
}

impl Default for SkySettings {
    /// No place set, midsummer at mid-afternoon, clear weather.
    fn default() -> Self {
        Self {
            location: None,
            north_deg: 0.0,
            date: DEFAULT_DATE,
            time_h: DEFAULT_TIME_H,
            utc_offset_h: 0.0,
            weather: Weather::Clear,
            cloud_cover: Weather::Clear.cloud_cover(),
            haze: Weather::Clear.haze(),
            hdri: None,
        }
    }
}

/// The whole-hour time zone a place at `longitude_deg` has by its longitude alone, a
/// starting point the user can correct (real zones follow borders and summer time).
#[must_use]
pub fn suggested_utc_offset(longitude_deg: f64) -> f64 {
    (longitude_deg / DEGREES_PER_HOUR)
        .round()
        .clamp(MIN_UTC_OFFSET_H, MAX_UTC_OFFSET_H)
}

/// An error for `value` outside `low..=high` (or NaN), naming it as `what`.
fn in_range(value: f64, low: f64, high: f64, what: &str) -> Result<(), String> {
    if (low..=high).contains(&value) {
        Ok(())
    } else {
        Err(format!("{what} must be between {low} and {high}"))
    }
}

impl SkySettings {
    /// Checks every value is in range (which also refuses NaN).
    ///
    /// # Errors
    /// A message naming the first value out of range.
    pub fn check(&self) -> Result<(), String> {
        if let Some(place) = self.location {
            place.check()?;
        }
        self.date.check()?;
        in_range(
            self.north_deg,
            -MAX_NORTH_DEG,
            MAX_NORTH_DEG,
            "the north offset",
        )?;
        in_range(self.time_h, 0.0, HOURS_PER_DAY, "the time of day")?;
        in_range(
            self.utc_offset_h,
            MIN_UTC_OFFSET_H,
            MAX_UTC_OFFSET_H,
            "the UTC offset",
        )?;
        in_range(self.cloud_cover, 0.0, 1.0, "the cloud cover")?;
        in_range(self.haze, 0.0, 1.0, "the haze")
    }

    /// These settings with `weather`'s cloud cover and haze.
    #[must_use]
    pub fn with_weather(self, weather: Weather) -> Self {
        Self {
            weather,
            cloud_cover: weather.cloud_cover(),
            haze: weather.haze(),
            ..self
        }
    }

    /// The place the sun is worked out for: the track's, else [`DEFAULT_PLACE`].
    #[must_use]
    pub fn place(&self) -> GeoPoint {
        self.location.unwrap_or(DEFAULT_PLACE)
    }

    /// Where the sun is at the set date and time.
    #[must_use]
    pub fn sun(&self) -> SunPosition {
        sun_position(self.place(), self.date, self.time_h, self.utc_offset_h)
    }

    /// The light these settings give.
    #[must_use]
    pub fn rig(&self) -> LightRig {
        match self.hdri {
            Some(sky) => sky.rig(self.sun(), self.north_deg, self.haze),
            None => light_rig(self.sun(), self.north_deg, self.cloud_cover, self.haze),
        }
    }

    /// The local clock time of golden hour on the set date (the sun
    /// [`GOLDEN_HOUR_ELEVATION_DEG`] up before sunset); `None` in polar day or night.
    #[must_use]
    pub fn golden_hour_h(&self) -> Option<f64> {
        time_at_elevation(
            self.place(),
            self.date,
            self.utc_offset_h,
            GOLDEN_HOUR_ELEVATION_DEG,
            true,
        )
    }
}

#[cfg(test)]
mod tests;
