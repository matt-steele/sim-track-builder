//! Sky and light (T-SKY): the sun's place from the track's latitude, longitude, date
//! and time; weather presets where overcast is its own lighting model; the light rig a
//! viewer applies (sun, sky colours and ambient light, clouds, haze, tone); and what AC
//! reads of all this (the sun's path and the track's geotags).
//!
//! In AC the game draws the sky, so only [`ac_sun`] and [`geotags`] reach the export.
//! In Formula Libre and the 3D preview we draw the sky, from [`LightRig`].

mod ac;
mod hdri;
mod place;
mod rig;
mod settings;
mod solar;
mod weather;

pub use ac::{AC_HEADING_AT_PLAN_NORTH_DEG, AcSun, ac_sun, geotags};
pub use hdri::{BakedSun, DIFFUSE_SUN_ELEVATION_DEG, HdriLook, HdriSky, SKY_BUDGET_BYTES};
pub use place::{CivilDate, GeoPoint, MAX_LATITUDE_DEG, MAX_LONGITUDE_DEG, MAX_YEAR, MIN_YEAR};
pub use rig::{
    AMBIENT_ENERGY, LightRig, Rgb, SUN_ENERGY, air_mass, light_rig, sun_tint, sun_vector,
};
pub use settings::{
    DEFAULT_DATE, DEFAULT_PLACE, DEFAULT_TIME_H, GOLDEN_HOUR_ELEVATION_DEG, HOURS_PER_DAY,
    MAX_NORTH_DEG, MAX_UTC_OFFSET_H, MIN_UTC_OFFSET_H, SkySettings, suggested_utc_offset,
};
pub use solar::{
    SolarDay, SunPosition, julian_day, noon_zenith_deg, solar_day, sun_position, time_at_elevation,
};
pub use weather::Weather;
