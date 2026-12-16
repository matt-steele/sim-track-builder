//! Unit tests for the parent module.
use super::*;

#[test]
fn geo_point_check_refuses_points_off_the_earth() {
    assert!(
        GeoPoint {
            latitude_deg: 36.6,
            longitude_deg: -121.8
        }
        .check()
        .is_ok()
    );
    assert!(
        GeoPoint {
            latitude_deg: 91.0,
            longitude_deg: 0.0
        }
        .check()
        .is_err()
    );
    assert!(
        GeoPoint {
            latitude_deg: 0.0,
            longitude_deg: -181.0
        }
        .check()
        .is_err()
    );
    assert!(
        GeoPoint {
            latitude_deg: f64::NAN,
            longitude_deg: 0.0
        }
        .check()
        .is_err()
    );
}

#[test]
fn is_leap_year_follows_the_gregorian_rules() {
    assert!(CivilDate::is_leap_year(2024));
    assert!(!CivilDate::is_leap_year(2026));
    assert!(!CivilDate::is_leap_year(1900));
    assert!(CivilDate::is_leap_year(2000));
}

#[test]
fn days_in_month_knows_february_and_bad_months() {
    assert_eq!(CivilDate::days_in_month(2024, 2), 29);
    assert_eq!(CivilDate::days_in_month(2026, 2), 28);
    assert_eq!(CivilDate::days_in_month(2026, 12), 31);
    assert_eq!(CivilDate::days_in_month(2026, 0), 0);
    assert_eq!(CivilDate::days_in_month(2026, 13), 0);
}

#[test]
fn check_refuses_dates_that_do_not_exist() {
    let ok = CivilDate {
        year: 2024,
        month: 2,
        day: 29,
    };
    assert!(ok.check().is_ok());
    for bad in [
        CivilDate { day: 30, ..ok },
        CivilDate { month: 13, ..ok },
        CivilDate { day: 0, ..ok },
        CivilDate { year: 1800, ..ok },
    ] {
        assert!(bad.check().is_err(), "{bad:?}");
    }
}
