//! Unit tests for the parent module. Expected values are from PROJ (pyproj 3).
use super::*;

/// Laguna Seca, the place used in the sky tests.
const LAGUNA: GeoPoint = GeoPoint {
    latitude_deg: 36.584,
    longitude_deg: -121.753,
};

/// Asserts two numbers agree within `tolerance`.
fn near(a: f64, b: f64, tolerance: f64) {
    assert!(
        (a - b).abs() <= tolerance,
        "{a} is not within {tolerance} of {b}"
    );
}

#[test]
fn ecef_round_trips_and_matches_proj() {
    let p = to_ecef(LAGUNA);
    near(p[0], -2_698_464.848_031_629, 1e-3);
    near(p[1], -4_360_160.386_811_837, 1e-3);
    near(p[2], 3_780_423.554_204_37, 1e-3);
    let back = from_ecef(p);
    near(back.latitude_deg, LAGUNA.latitude_deg, 1e-10);
    near(back.longitude_deg, LAGUNA.longitude_deg, 1e-10);
}

#[test]
fn eccentricity_is_wgs84s() {
    near(eccentricity_sq(), 0.006_694_379_990_14, 1e-14);
}

#[test]
fn plane_points_land_where_proj_puts_them() {
    // A millionth of a degree is about 10 cm.
    let plane = TangentPlane::new(LAGUNA);
    let p = plane.to_geo(3000.0, -2000.0);
    near(p.latitude_deg, 36.565_972_351_6, 1e-7);
    near(p.longitude_deg, -121.719_486_081_8, 1e-7);
    let q = plane.to_geo(0.0, 5000.0);
    near(q.latitude_deg, 36.629_057_098_5, 1e-7);
    near(q.longitude_deg, LAGUNA.longitude_deg, 1e-9);
    // The origin is the origin.
    let o = plane.to_geo(0.0, 0.0);
    near(o.latitude_deg, LAGUNA.latitude_deg, 1e-10);
}

#[test]
fn utm_zones_and_meridians() {
    assert_eq!(utm_zone(-121.753), 10);
    assert_eq!(utm_zone(-180.0), 1);
    assert_eq!(utm_zone(180.0), 60);
    assert_eq!(utm_zone(15.5), 33);
    near(utm_central_meridian_deg(10), -123.0, 1e-12);
    near(utm_central_meridian_deg(33), 15.0, 1e-12);
}

#[test]
fn utm_forward_matches_proj_to_a_millimetre() {
    let (e, n) = utm_forward(LAGUNA, 10, false);
    near(e, 611_557.243_876_433_6, 1e-3);
    near(n, 4_049_449.355_621_315_5, 1e-3);
    let on_meridian = GeoPoint {
        latitude_deg: 36.0,
        longitude_deg: -123.0,
    };
    let (e, n) = utm_forward(on_meridian, 10, false);
    near(e, 500_000.0, 1e-3);
    near(n, 3_983_948.453_335_665_6, 1e-3);
    let north = GeoPoint {
        latitude_deg: 45.2,
        longitude_deg: -120.5,
    };
    let (e, n) = utm_forward(north, 10, false);
    near(e, 696_351.200_961_745_3, 1e-3);
    near(n, 5_008_208.824_334_689, 1e-3);
    let cape = GeoPoint {
        latitude_deg: -33.9,
        longitude_deg: 15.5,
    };
    let (e, n) = utm_forward(cape, 33, true);
    near(e, 546_228.176_321_920_8, 1e-3);
    near(n, 6_248_819.230_249_108, 1e-3);
}

#[test]
fn web_mercator_matches_proj() {
    let (x, y) = web_mercator(LAGUNA);
    near(x, -13_553_481.962_553_438, 1e-3);
    near(y, 4_381_279.294_604_775_5, 1e-3);
}
