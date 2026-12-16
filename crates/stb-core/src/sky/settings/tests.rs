//! Unit tests for the parent module.
use super::*;

/// Laguna Seca in December, as the test save sets it.
fn laguna() -> SkySettings {
    SkySettings {
        location: Some(GeoPoint {
            latitude_deg: 36.584,
            longitude_deg: -121.753,
        }),
        date: CivilDate {
            year: 2026,
            month: 12,
            day: 16,
        },
        time_h: 9.5,
        utc_offset_h: -8.0,
        ..SkySettings::default()
    }
}

#[test]
fn suggested_utc_offset_rounds_longitude_to_whole_hours() {
    assert_eq!(suggested_utc_offset(-121.753), -8.0);
    assert_eq!(suggested_utc_offset(11.37), 1.0);
    assert_eq!(suggested_utc_offset(179.9), 12.0);
}

#[test]
fn in_range_accepts_the_ends_and_refuses_nan() {
    assert!(in_range(0.0, 0.0, 1.0, "x").is_ok());
    assert!(in_range(1.0, 0.0, 1.0, "x").is_ok());
    assert!(in_range(f64::NAN, 0.0, 1.0, "x").unwrap_err().contains('x'));
}

#[test]
fn check_refuses_every_value_out_of_range() {
    assert!(SkySettings::default().check().is_ok());
    assert!(laguna().check().is_ok());
    let base = laguna();
    for bad in [
        SkySettings {
            location: Some(GeoPoint {
                latitude_deg: 95.0,
                longitude_deg: 0.0,
            }),
            ..base
        },
        SkySettings {
            date: CivilDate {
                day: 32,
                ..base.date
            },
            ..base
        },
        SkySettings {
            north_deg: 181.0,
            ..base
        },
        SkySettings {
            time_h: 24.5,
            ..base
        },
        SkySettings {
            utc_offset_h: -13.0,
            ..base
        },
        SkySettings {
            cloud_cover: 1.1,
            ..base
        },
        SkySettings { haze: -0.1, ..base },
    ] {
        assert!(bad.check().is_err(), "{bad:?}");
    }
}

#[test]
fn with_weather_sets_the_presets_cover_and_haze() {
    let grey = laguna().with_weather(Weather::Overcast);
    assert_eq!(grey.weather, Weather::Overcast);
    assert_eq!(grey.cloud_cover, Weather::Overcast.cloud_cover());
    assert_eq!(grey.haze, Weather::Overcast.haze());
    assert_eq!(grey.time_h, laguna().time_h);
}

#[test]
fn place_falls_back_to_the_default() {
    assert_eq!(SkySettings::default().place(), DEFAULT_PLACE);
    assert_eq!(laguna().place(), laguna().location.unwrap());
}

#[test]
fn sun_and_rig_follow_the_settings() {
    // Laguna at 9:30 on 16 December: about 20 degrees up in the south-east.
    let sun = laguna().sun();
    assert!((sun.elevation_deg - 20.088).abs() < 0.1 && (sun.azimuth_deg - 142.813).abs() < 0.1);
    let rig = laguna().rig();
    assert!(
        rig.to_sun[0] > 0.0 && rig.to_sun[2] > 0.0,
        "south-east is +x, +z"
    );
}

#[test]
fn golden_hour_is_before_sunset() {
    let at = laguna().golden_hour_h().unwrap();
    assert!((15.0..17.0).contains(&at), "{at}");
    let polar = SkySettings {
        location: Some(GeoPoint {
            latitude_deg: 85.0,
            longitude_deg: 0.0,
        }),
        ..laguna()
    };
    assert_eq!(polar.golden_hour_h(), None);
}

#[test]
fn settings_save_in_camel_case_and_read_back_with_defaults() {
    let text = serde_json::to_value(laguna()).unwrap();
    assert!(text.get("utcOffsetH").is_some() && text.get("cloudCover").is_some());
    let back: SkySettings = serde_json::from_value(text).unwrap();
    assert_eq!(back, laguna());
    let sparse: SkySettings = serde_json::from_value(serde_json::json!({"timeH": 8.0})).unwrap();
    assert_eq!(
        sparse,
        SkySettings {
            time_h: 8.0,
            ..SkySettings::default()
        }
    );
}

#[test]
fn a_photographic_sky_replaces_the_procedural_light() {
    let plain = laguna();
    let photo = SkySettings {
        hdri: Some(HdriSky::Overcast),
        ..plain
    };
    assert!(plain.rig().hdri.is_none());
    assert_eq!(photo.rig().hdri.unwrap().id, "overcast");
    assert!(photo.rig().overcast > plain.rig().overcast);
}

#[test]
fn the_photographic_sky_is_saved_only_when_chosen() {
    let plain = serde_json::to_value(laguna()).unwrap();
    assert!(plain.get("hdri").is_none());
    let photo = SkySettings {
        hdri: Some(HdriSky::Sunset),
        ..laguna()
    };
    let text = serde_json::to_string(&photo).unwrap();
    assert!(text.contains("\"hdri\":\"sunset\""));
    assert_eq!(serde_json::from_str::<SkySettings>(&text).unwrap(), photo);
    assert!(serde_json::from_str::<SkySettings>("{\"hdri\":\"moon\"}").is_err());
}
