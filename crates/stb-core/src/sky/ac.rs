//! What AC reads of the sky from a track: the sun's path in `data/lighting.ini` and
//! the place in `ui_track.json`'s `geotags`. AC draws its own sky and picks the time of
//! day and weather per session, so nothing else of [`SkySettings`] is exported.
//!
//! `SUN_PITCH_ANGLE` is the sun's zenith angle at noon (0 overhead, 90 at the horizon),
//! so it is worked out for the track's latitude on the set date. `SUN_HEADING_ANGLE`
//! turns the sun's path counter-clockwise round the track, which is how a track says
//! where north is. Which heading puts north at AC's -z is not documented; we take 0
//! (see [`AC_HEADING_AT_PLAN_NORTH_DEG`]) until the sun-direction check in AC confirms it.

use super::place::GeoPoint;
use super::settings::SkySettings;
use super::solar::noon_zenith_deg;

/// The `SUN_HEADING_ANGLE` that puts true north at the plan's north (-z in AC's world).
/// An assumption until checked in AC (see the module notes).
pub const AC_HEADING_AT_PLAN_NORTH_DEG: f64 = 0.0;
/// A full turn, degrees.
const FULL_TURN_DEG: f64 = 360.0;
/// Decimal places written for a geotag coordinate (about 10 m).
const GEOTAG_DECIMALS: usize = 4;

/// The two numbers of `data/lighting.ini`, in whole degrees as Mugello writes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcSun {
    /// `SUN_PITCH_ANGLE`: the sun's zenith angle at noon.
    pub pitch_deg: i32,
    /// `SUN_HEADING_ANGLE`: the path's turn counter-clockwise, 0 to 359.
    pub heading_deg: i32,
}

/// Rounds a whole-degree angle that is already within `-360..=360` to an `i32`.
#[allow(clippy::cast_possible_truncation)]
fn whole_degrees(angle: f64) -> i32 {
    // The callers pass angles within a turn, so the cast cannot truncate.
    angle.round() as i32
}

/// The sun AC should use for a track with `sky`.
#[must_use]
pub fn ac_sun(sky: &SkySettings) -> AcSun {
    // Noon height from the latitude and date; the heading from where north is.
    let pitch = noon_zenith_deg(sky.place().latitude_deg, sky.date);
    let heading = (AC_HEADING_AT_PLAN_NORTH_DEG - sky.north_deg).rem_euclid(FULL_TURN_DEG);
    AcSun {
        pitch_deg: whole_degrees(pitch),
        heading_deg: whole_degrees(heading).rem_euclid(whole_degrees(FULL_TURN_DEG)),
    }
}

/// `place` as the two `geotags` strings, such as `"36.5840 N"` and `"121.7530 W"`;
/// Content Manager and Custom Shaders Patch read this form.
#[must_use]
pub fn geotags(place: GeoPoint) -> [String; 2] {
    // The hemisphere letter carries the sign.
    let tag = |value: f64, positive: char, negative: char| {
        let letter = if value < 0.0 { negative } else { positive };
        format!("{:.*} {letter}", GEOTAG_DECIMALS, value.abs())
    };
    [
        tag(place.latitude_deg, 'N', 'S'),
        tag(place.longitude_deg, 'E', 'W'),
    ]
}

#[cfg(test)]
mod tests;
