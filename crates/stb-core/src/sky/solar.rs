//! Where the sun is in the sky for a place, date and clock time.
//!
//! This is the NOAA solar calculator's method (public domain, after Jean Meeus,
//! "Astronomical Algorithms"), good to a small fraction of a degree between 1901 and
//! 2099. The elevation is geometric: atmospheric refraction, which lifts the sun by
//! about half a degree at the horizon, is left out, because nothing drawn here needs it.

use super::place::{CivilDate, GeoPoint};

/// Julian day number of 2000-01-01 12:00 UTC (the J2000.0 epoch).
const J2000_JD: f64 = 2_451_545.0;
/// Days in a Julian century.
const DAYS_PER_CENTURY: f64 = 36_525.0;
/// Minutes in a day, and in an hour.
const MINUTES_PER_DAY: f64 = 1_440.0;
const MINUTES_PER_HOUR: f64 = 60.0;
/// Minutes of clock time per degree of the earth's turn (4 minutes per degree).
const MINUTES_PER_DEGREE: f64 = 4.0;
/// Clock minutes at local noon.
const NOON_MINUTES: f64 = 720.0;
/// A full turn and half a turn, degrees.
const FULL_TURN_DEG: f64 = 360.0;
const HALF_TURN_DEG: f64 = 180.0;
/// A right angle, degrees: a zenith angle of 90 is the horizon.
const RIGHT_ANGLE_DEG: f64 = 90.0;

/// The sun's place in the sky as seen from the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SunPosition {
    /// Height above the horizon, degrees (negative below it).
    pub elevation_deg: f64,
    /// Compass bearing, degrees clockwise from true north (90 is east).
    pub azimuth_deg: f64,
}

/// The sun's declination and the equation of time on one day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolarDay {
    /// Angle of the sun north of the celestial equator, degrees.
    pub declination_deg: f64,
    /// How far sundial time runs ahead of mean clock time, minutes.
    pub equation_of_time_min: f64,
}

/// The Julian day of `date` at `utc_hours` (Gregorian calendar, Meeus chapter 7).
#[must_use]
pub fn julian_day(date: CivilDate, utc_hours: f64) -> f64 {
    // January and February count as months 13 and 14 of the year before.
    let (year, month) = if date.month <= 2 {
        (date.year - 1, date.month + 12)
    } else {
        (date.year, date.month)
    };
    let (year, month, day) = (f64::from(year), f64::from(month), f64::from(date.day));
    // The Gregorian correction for the leap days the Julian calendar adds.
    let century = (year / 100.0).floor();
    let correction = 2.0 - century + (century / 4.0).floor();
    (365.25 * (year + 4716.0)).floor() + (30.6001 * (month + 1.0)).floor() + day + correction
        - 1524.5
        + utc_hours / 24.0
}

/// The sun's declination and the equation of time at Julian day `jd` (NOAA's series).
#[must_use]
pub fn solar_day(jd: f64) -> SolarDay {
    // Julian centuries since J2000.0, then the sun's mean longitude and anomaly.
    let cy = (jd - J2000_JD) / DAYS_PER_CENTURY;
    let mean_long =
        (280.466_46 + cy * (36_000.769_83 + cy * 0.000_303_2)).rem_euclid(FULL_TURN_DEG);
    let anomaly = (357.529_11 + cy * (35_999.050_29 - 0.000_153_7 * cy)).to_radians();
    let ecc = 0.016_708_634 - cy * (0.000_042_037 + 0.000_000_126_7 * cy);
    // The equation of centre gives the true longitude; nutation gives the apparent one.
    let centre = anomaly.sin() * (1.914_602 - cy * (0.004_817 + 0.000_014 * cy))
        + (2.0 * anomaly).sin() * (0.019_993 - 0.000_101 * cy)
        + (3.0 * anomaly).sin() * 0.000_289;
    let omega = (125.04 - 1_934.136 * cy).to_radians();
    let apparent = (mean_long + centre - 0.005_69 - 0.004_78 * omega.sin()).to_radians();
    // The tilt of the earth's axis, corrected for nutation.
    let seconds = 21.448 - cy * (46.815 + cy * (0.000_59 - cy * 0.001_813));
    let obliquity = (23.0 + (26.0 + seconds / 60.0) / 60.0 + 0.002_56 * omega.cos()).to_radians();
    let declination = (obliquity.sin() * apparent.sin()).asin();
    // The equation of time, from the same terms.
    let tilt = (obliquity / 2.0).tan().powi(2);
    let long2 = 2.0 * mean_long.to_radians();
    let eot = tilt * long2.sin() - 2.0 * ecc * anomaly.sin()
        + 4.0 * ecc * tilt * anomaly.sin() * long2.cos()
        - 0.5 * tilt * tilt * (2.0 * long2).sin()
        - 1.25 * ecc * ecc * (2.0 * anomaly).sin();
    SolarDay {
        declination_deg: declination.to_degrees(),
        equation_of_time_min: MINUTES_PER_DEGREE * eot.to_degrees(),
    }
}

/// The solar day at local clock time `local_h` on `date`, in a zone `utc_offset_h`
/// hours ahead of UTC.
fn day_at(date: CivilDate, local_h: f64, utc_offset_h: f64) -> SolarDay {
    solar_day(julian_day(date, local_h - utc_offset_h))
}

/// Where the sun is from `place` on `date` at local clock time `local_h` (hours after
/// midnight), in a time zone `utc_offset_h` hours ahead of UTC (negative to the west).
#[must_use]
pub fn sun_position(
    place: GeoPoint,
    date: CivilDate,
    local_h: f64,
    utc_offset_h: f64,
) -> SunPosition {
    // True solar time gives the hour angle: zero when the sun crosses the meridian.
    let day = day_at(date, local_h, utc_offset_h);
    let solar_min = (local_h * MINUTES_PER_HOUR
        + day.equation_of_time_min
        + MINUTES_PER_DEGREE * place.longitude_deg
        - MINUTES_PER_HOUR * utc_offset_h)
        .rem_euclid(MINUTES_PER_DAY);
    let hour_angle = solar_min / MINUTES_PER_DEGREE - HALF_TURN_DEG;
    // Spherical trigonometry for the zenith angle, then the bearing.
    let (lat, dec, ha) = (
        place.latitude_deg.to_radians(),
        day.declination_deg.to_radians(),
        hour_angle.to_radians(),
    );
    let cos_zenith = (lat.sin() * dec.sin() + lat.cos() * dec.cos() * ha.cos()).clamp(-1.0, 1.0);
    let zenith = cos_zenith.acos();
    SunPosition {
        elevation_deg: RIGHT_ANGLE_DEG - zenith.to_degrees(),
        azimuth_deg: azimuth_deg(lat, dec, hour_angle, zenith),
    }
}

/// The sun's compass bearing from latitude `lat` and declination `dec` (radians), the
/// hour angle (degrees) and the zenith angle (radians). Straight overhead, or at a
/// pole, the bearing is undefined and is due south of the meridian (180).
fn azimuth_deg(lat: f64, dec: f64, hour_angle_deg: f64, zenith: f64) -> f64 {
    let denominator = lat.cos() * zenith.sin();
    if denominator.abs() < f64::EPSILON {
        return HALF_TURN_DEG;
    }
    // The angle from north, then mirrored into the afternoon (west) half when past noon.
    let from_north = ((lat.sin() * zenith.cos() - dec.sin()) / denominator)
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees();
    if hour_angle_deg > 0.0 {
        (from_north + HALF_TURN_DEG).rem_euclid(FULL_TURN_DEG)
    } else {
        (3.0 * HALF_TURN_DEG - from_north).rem_euclid(FULL_TURN_DEG)
    }
}

/// The sun's zenith angle at solar noon on `date` at latitude `latitude_deg`: 0 when it
/// passes straight overhead, 90 when it only touches the horizon (capped there).
#[must_use]
pub fn noon_zenith_deg(latitude_deg: f64, date: CivilDate) -> f64 {
    // The declination at noon UTC is within a few hundredths of a degree all day.
    let day = solar_day(julian_day(date, NOON_MINUTES / MINUTES_PER_HOUR));
    (latitude_deg - day.declination_deg)
        .abs()
        .min(RIGHT_ANGLE_DEG)
}

/// The local clock time (hours) at which the sun stands `elevation_deg` above the
/// horizon on `date` at `place`, in the afternoon or the morning; `None` when it never
/// reaches that height that day, or never sinks below it.
#[must_use]
pub fn time_at_elevation(
    place: GeoPoint,
    date: CivilDate,
    utc_offset_h: f64,
    elevation_deg: f64,
    afternoon: bool,
) -> Option<f64> {
    // The day's values at local noon are close enough for a time to the minute.
    let day = day_at(date, NOON_MINUTES / MINUTES_PER_HOUR, utc_offset_h);
    let (lat, dec) = (
        place.latitude_deg.to_radians(),
        day.declination_deg.to_radians(),
    );
    let cos_ha =
        (elevation_deg.to_radians().sin() - lat.sin() * dec.sin()) / (lat.cos() * dec.cos());
    if !(-1.0..=1.0).contains(&cos_ha) {
        return None;
    }
    // Solar noon in clock minutes, then the hour angle either side of it.
    let noon = NOON_MINUTES - MINUTES_PER_DEGREE * place.longitude_deg - day.equation_of_time_min
        + MINUTES_PER_HOUR * utc_offset_h;
    let half_arc = MINUTES_PER_DEGREE * cos_ha.acos().to_degrees();
    let minutes = if afternoon {
        noon + half_arc
    } else {
        noon - half_arc
    };
    Some(minutes.rem_euclid(MINUTES_PER_DAY) / MINUTES_PER_HOUR)
}

#[cfg(test)]
mod tests;
