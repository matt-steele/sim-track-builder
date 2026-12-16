//! Unit tests for the parent module. Reference positions come from the `astral`
//! Python package (geometric elevation, no refraction).
use super::*;

/// Laguna Seca, the test track's place.
const LAGUNA: GeoPoint = GeoPoint {
    latitude_deg: 36.584,
    longitude_deg: -121.753,
};

/// A date.
fn date(year: i32, month: u32, day: u32) -> CivilDate {
    CivilDate { year, month, day }
}

/// Asserts the sun at `place`, `day`, `local_h`, `offset` is at `elevation`, `azimuth` within a tenth of a degree.
fn assert_sun(
    place: GeoPoint,
    day: CivilDate,
    local_h: f64,
    offset: f64,
    elevation: f64,
    azimuth: f64,
) {
    let sun = sun_position(place, day, local_h, offset);
    assert!(
        (sun.elevation_deg - elevation).abs() < 0.1,
        "{sun:?} vs {elevation}"
    );
    assert!(
        (sun.azimuth_deg - azimuth).abs() < 0.1,
        "{sun:?} vs {azimuth}"
    );
}

#[test]
fn julian_day_matches_meeus_examples() {
    // Meeus 7.a: 1957 October 4.81 is JD 2436116.31; J2000.0 is 2451545.0.
    assert!((julian_day(date(1957, 10, 4), 0.81 * 24.0) - 2_436_116.31).abs() < 1e-6);
    assert!((julian_day(date(2000, 1, 1), 12.0) - J2000_JD).abs() < 1e-9);
    // January and February count as months of the year before.
    assert!(
        (julian_day(date(2000, 3, 1), 0.0) - julian_day(date(2000, 2, 29), 0.0) - 1.0).abs() < 1e-9
    );
}

#[test]
fn solar_day_has_the_known_declination_and_equation_of_time() {
    // Near the June solstice the declination is about +23.44 degrees; in early
    // November sundials run about 16.4 minutes fast.
    let june = solar_day(julian_day(date(2026, 6, 21), 12.0));
    assert!((june.declination_deg - 23.44).abs() < 0.05, "{june:?}");
    let november = solar_day(julian_day(date(2026, 11, 3), 12.0));
    assert!(
        (november.equation_of_time_min - 16.4).abs() < 0.2,
        "{november:?}"
    );
}

#[test]
fn day_at_takes_the_time_zone_into_account() {
    // 13:00 at UTC-7 is 20:00 UTC.
    assert_eq!(
        day_at(date(2026, 6, 21), 13.0, -7.0),
        solar_day(julian_day(date(2026, 6, 21), 20.0))
    );
}

#[test]
fn sun_position_matches_reference_values() {
    assert_sun(LAGUNA, date(2026, 6, 21), 13.0, -7.0, 76.714, 171.075);
    assert_sun(LAGUNA, date(2026, 12, 16), 9.5, -8.0, 20.088, 142.813);
    let mugello = GeoPoint {
        latitude_deg: 43.9975,
        longitude_deg: 11.3719,
    };
    assert_sun(mugello, date(2026, 3, 20), 17.25, 1.0, 11.965, 258.231);
    let sydney = GeoPoint {
        latitude_deg: -33.8,
        longitude_deg: 151.2,
    };
    assert_sun(sydney, date(2026, 1, 5), 7.0, 11.0, 12.313, 109.163);
}

#[test]
fn azimuth_deg_is_east_in_the_morning_and_west_in_the_afternoon() {
    let (lat, dec) = (45f64.to_radians(), 0.0);
    let zenith = 60f64.to_radians();
    assert!((0.0..180.0).contains(&azimuth_deg(lat, dec, -30.0, zenith)));
    assert!((180.0..360.0).contains(&azimuth_deg(lat, dec, 30.0, zenith)));
    // Overhead the bearing is undefined and reads as due south.
    assert_eq!(azimuth_deg(lat, dec, 0.0, 0.0), HALF_TURN_DEG);
}

#[test]
fn noon_zenith_follows_latitude_and_season() {
    // At the equinox the noon zenith angle is about the latitude.
    assert!((noon_zenith_deg(45.0, date(2026, 3, 20)) - 45.0).abs() < 0.5);
    // Laguna at midsummer: 36.6 - 23.4 = 13.1 degrees.
    assert!((noon_zenith_deg(LAGUNA.latitude_deg, date(2026, 6, 21)) - 13.14).abs() < 0.1);
    // Polar night is capped at the horizon.
    assert_eq!(noon_zenith_deg(-89.0, date(2026, 6, 21)), RIGHT_ANGLE_DEG);
}

#[test]
fn time_at_elevation_brackets_noon_and_is_none_in_polar_day() {
    let morning = time_at_elevation(LAGUNA, date(2026, 6, 21), -7.0, 6.0, false).unwrap();
    let evening = time_at_elevation(LAGUNA, date(2026, 6, 21), -7.0, 6.0, true).unwrap();
    assert!(morning < 7.0 && evening > 19.0, "{morning} {evening}");
    // At that time the sun really is 6 degrees up.
    let sun = sun_position(LAGUNA, date(2026, 6, 21), evening, -7.0);
    assert!((sun.elevation_deg - 6.0).abs() < 0.2, "{sun:?}");
    let arctic = GeoPoint {
        latitude_deg: 80.0,
        longitude_deg: 0.0,
    };
    assert_eq!(
        time_at_elevation(arctic, date(2026, 6, 21), 0.0, 6.0, true),
        None
    );
}
