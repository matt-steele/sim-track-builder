//! Unit tests for the parent module.
use super::*;

/// A GeoKey directory holding `keys` (id, value) inline.
fn directory(keys: &[(u16, u16)]) -> Vec<u16> {
    let mut d = vec![1, 1, 0, keys.len() as u16];
    for &(id, value) in keys {
        d.extend([id, 0, 1, value]);
    }
    d
}

/// Laguna Seca.
const LAGUNA: GeoPoint = GeoPoint {
    latitude_deg: 36.584,
    longitude_deg: -121.753,
};

#[test]
fn project_uses_each_projection() {
    assert_eq!(Crs::Geographic.project(LAGUNA), (-121.753, 36.584));
    let (e, _) = Crs::Utm {
        zone: 10,
        south: false,
    }
    .project(LAGUNA);
    assert!((e - 611_557.244).abs() < 0.01);
    let (x, _) = Crs::WebMercator.project(LAGUNA);
    assert!((x + 13_553_481.963).abs() < 0.01);
}

#[test]
fn key_value_finds_inline_keys_only() {
    let mut d = directory(&[(KEY_MODEL_TYPE, 2), (KEY_GEOGRAPHIC_TYPE, 4326)]);
    assert_eq!(key_value(&d, KEY_MODEL_TYPE), Some(2));
    assert_eq!(key_value(&d, KEY_GEOGRAPHIC_TYPE), Some(4326));
    assert_eq!(key_value(&d, KEY_RASTER_TYPE), None);
    // A key stored in another tag is not read as inline.
    d.extend([KEY_RASTER_TYPE, 34736, 1, 0]);
    assert_eq!(key_value(&d, KEY_RASTER_TYPE), None);
    assert_eq!(key_value(&[1, 1], KEY_MODEL_TYPE), None);
}

#[test]
fn utm_of_knows_the_families() {
    assert_eq!(
        utm_of(32610),
        Some(Crs::Utm {
            zone: 10,
            south: false
        })
    );
    assert_eq!(
        utm_of(32733),
        Some(Crs::Utm {
            zone: 33,
            south: true
        })
    );
    assert_eq!(
        utm_of(26910),
        Some(Crs::Utm {
            zone: 10,
            south: false
        })
    );
    assert_eq!(
        utm_of(25832),
        Some(Crs::Utm {
            zone: 32,
            south: false
        })
    );
    assert_eq!(
        utm_of(28356),
        Some(Crs::Utm {
            zone: 56,
            south: true
        })
    );
    assert_eq!(
        utm_of(7856),
        Some(Crs::Utm {
            zone: 56,
            south: true
        })
    );
    assert_eq!(utm_of(32661), None);
    assert_eq!(utm_of(26924), None);
    assert_eq!(utm_of(27700), None);
    assert_eq!(utm_of(0), None);
}

#[test]
fn unit_metres_knows_metres_and_feet() {
    assert_eq!(unit_metres(9001), Some(1.0));
    assert_eq!(unit_metres(9002), Some(0.3048));
    assert!((unit_metres(9003).unwrap() - 0.304_800_6).abs() < 1e-7);
    assert_eq!(unit_metres(9036), None);
}

#[test]
fn read_geokeys_reads_supported_files() {
    let geo = read_geokeys(&directory(&[
        (KEY_MODEL_TYPE, 2),
        (KEY_GEOGRAPHIC_TYPE, 4269),
    ]));
    assert_eq!(
        geo,
        Ok(GeoKeys {
            crs: Crs::Geographic,
            pixel_is_point: false,
            vertical_scale: 1.0
        })
    );
    let utm = read_geokeys(&directory(&[
        (KEY_MODEL_TYPE, 1),
        (KEY_PROJECTED_TYPE, 32610),
        (KEY_RASTER_TYPE, 2),
        (KEY_VERTICAL_UNITS, 9002),
    ]))
    .unwrap();
    assert_eq!(
        utm.crs,
        Crs::Utm {
            zone: 10,
            south: false
        }
    );
    assert!(utm.pixel_is_point);
    assert_eq!(utm.vertical_scale, 0.3048);
    let merc = read_geokeys(&directory(&[
        (KEY_MODEL_TYPE, 1),
        (KEY_PROJECTED_TYPE, 3857),
    ]));
    assert_eq!(merc.unwrap().crs, Crs::WebMercator);
}

#[test]
fn read_geokeys_refuses_what_it_does_not_know() {
    let unsupported = |d: &[(u16, u16)]| {
        matches!(
            read_geokeys(&directory(d)),
            Err(DemError::UnsupportedProjection(_))
        )
    };
    assert!(unsupported(&[
        (KEY_MODEL_TYPE, 1),
        (KEY_PROJECTED_TYPE, 27700)
    ]));
    assert!(unsupported(&[
        (KEY_MODEL_TYPE, 2),
        (KEY_GEOGRAPHIC_TYPE, 4277)
    ]));
    assert!(unsupported(&[(KEY_MODEL_TYPE, 2)]));
    assert!(unsupported(&[(KEY_MODEL_TYPE, 3)]));
    // UTM in feet, and heights in an unknown unit.
    assert!(unsupported(&[
        (KEY_MODEL_TYPE, 1),
        (KEY_PROJECTED_TYPE, 32610),
        (KEY_PROJ_LINEAR_UNITS, 9002)
    ]));
    assert!(unsupported(&[
        (KEY_MODEL_TYPE, 2),
        (KEY_GEOGRAPHIC_TYPE, 4326),
        (KEY_VERTICAL_UNITS, 9036)
    ]));
    // Latitude and longitude in radians or grads, not degrees.
    assert!(unsupported(&[
        (KEY_MODEL_TYPE, 2),
        (KEY_GEOGRAPHIC_TYPE, 4326),
        (KEY_GEOG_ANGULAR_UNITS, 9101)
    ]));
    assert!(!unsupported(&[
        (KEY_MODEL_TYPE, 2),
        (KEY_GEOGRAPHIC_TYPE, 4326),
        (KEY_GEOG_ANGULAR_UNITS, 9122)
    ]));
    assert_eq!(read_geokeys(&directory(&[])), Err(DemError::NoGeoreference));
}
