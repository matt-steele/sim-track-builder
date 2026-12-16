//! Unit tests for the parent module.
use super::*;

/// The JSON `text` parsed.
fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn sky_json_holds_settings_rig_and_golden_hour() {
    let value = parse(&Session::default().sky_json());
    assert_eq!(value["settings"]["weather"], "clear");
    assert!(value["rig"]["sun_energy"].as_f64().unwrap() > 0.0);
    assert!(value["golden_hour_h"].as_f64().unwrap() > 15.0);
    assert_eq!(value["suggested_utc_offset_h"], 0.0);
}

#[test]
fn set_sky_json_is_one_undo_step_and_refuses_bad_values() {
    let mut session = Session::default();
    let text = r#"{"location":{"latitudeDeg":36.584,"longitudeDeg":-121.753},"timeH":9.5,"utcOffsetH":-8.0}"#;
    session.set_sky_json(text).unwrap();
    let value = parse(&session.sky_json());
    assert_eq!(value["settings"]["location"]["latitudeDeg"], 36.584);
    assert_eq!(value["suggested_utc_offset_h"], -8.0);
    assert!(session.set_sky_json(r#"{"timeH": 30.0}"#).is_err());
    assert!(session.set_sky_json("not json").is_err());
    assert_eq!(parse(&session.sky_json())["settings"]["timeH"], 9.5);
}

#[test]
fn a_weather_preset_sets_cover_and_haze_only() {
    let session = Session::default();
    let grey = parse(&session.sky_with_weather_json("overcast").unwrap());
    assert_eq!(grey["weather"], "overcast");
    assert!(grey["cloudCover"].as_f64().unwrap() > 0.9);
    assert_eq!(
        grey["timeH"],
        parse(&session.sky_json())["settings"]["timeH"]
    );
    assert!(session.sky_with_weather_json("snow").is_err());
}

#[test]
fn options_list_every_weather_with_the_limits() {
    let options = parse(&Session::sky_options_json());
    assert_eq!(
        options["weathers"].as_array().unwrap().len(),
        Weather::ALL.len()
    );
    assert_eq!(options["hours"], 24.0);
    assert_eq!(options["min_utc_offset_h"], -12.0);
}

#[test]
fn options_list_every_photographic_sky() {
    let options = parse(&Session::sky_options_json());
    let skies = options["hdris"].as_array().unwrap();
    assert_eq!(skies.len(), HdriSky::ALL.len());
    assert_eq!(skies[0]["id"], "clearNoon");
}

#[test]
fn a_photographic_sky_is_saved_and_lights_the_rig() {
    let mut session = Session::default();
    let mut settings = parse(&session.sky_json())["settings"].clone();
    settings["hdri"] = "sunset".into();
    assert_eq!(session.set_sky_json(&settings.to_string()), Ok(()));
    let state = parse(&session.sky_json());
    assert_eq!(state["settings"]["hdri"], "sunset");
    assert_eq!(state["rig"]["hdri"]["id"], "sunset");
    assert!(
        state["rig"]["hdri"]["file"]
            .as_str()
            .unwrap()
            .starts_with("res://")
    );
}

#[test]
fn options_carry_the_place_and_year_limits() {
    let options = parse(&Session::sky_options_json());
    assert_eq!(options["max_latitude_deg"], 90.0);
    assert_eq!(options["max_longitude_deg"], 180.0);
    assert_eq!(options["min_year"], 1901);
    assert_eq!(options["max_year"], 2099);
}
