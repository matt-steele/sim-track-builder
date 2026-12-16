//! Unit tests for the parent module.
use super::*;
use crate::sky::CivilDate;

#[test]
fn whole_degrees_rounds_to_nearest() {
    assert_eq!(whole_degrees(34.6), 35);
    assert_eq!(whole_degrees(-0.4), 0);
}

#[test]
fn ac_sun_uses_the_noon_height_and_north() {
    // Laguna at midsummer: the noon zenith is about 13 degrees.
    let sky = SkySettings {
        location: Some(GeoPoint {
            latitude_deg: 36.584,
            longitude_deg: -121.753,
        }),
        date: CivilDate {
            year: 2026,
            month: 6,
            day: 21,
        },
        ..SkySettings::default()
    };
    assert_eq!(
        ac_sun(&sky),
        AcSun {
            pitch_deg: 13,
            heading_deg: 0
        }
    );
    // North turned 30 degrees clockwise turns the path back 30 degrees.
    let turned = SkySettings {
        north_deg: 30.0,
        ..sky
    };
    assert_eq!(ac_sun(&turned).heading_deg, 330);
    let back = SkySettings {
        north_deg: -30.0,
        ..sky
    };
    assert_eq!(ac_sun(&back).heading_deg, 30);
    // A whole turn reads as 0, never 360.
    let almost = SkySettings {
        north_deg: 0.2,
        ..sky
    };
    assert_eq!(ac_sun(&almost).heading_deg, 0);
}

#[test]
fn geotags_carry_the_hemisphere_letters() {
    let laguna = GeoPoint {
        latitude_deg: 36.584,
        longitude_deg: -121.753,
    };
    assert_eq!(
        geotags(laguna),
        ["36.5840 N".to_owned(), "121.7530 W".to_owned()]
    );
    let sydney = GeoPoint {
        latitude_deg: -33.8,
        longitude_deg: 151.2,
    };
    assert_eq!(
        geotags(sydney),
        ["33.8000 S".to_owned(), "151.2000 E".to_owned()]
    );
}
