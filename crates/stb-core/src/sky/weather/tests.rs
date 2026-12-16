//! Unit tests for the parent module.
use super::*;

#[test]
fn ids_round_trip_and_unknown_ids_are_none() {
    for weather in Weather::ALL {
        assert_eq!(Weather::from_id(weather.id()), Some(weather));
    }
    assert_eq!(Weather::from_id("snow"), None);
}

#[test]
fn every_preset_has_a_label() {
    assert!(Weather::ALL.iter().all(|w| !w.label().is_empty()));
}

#[test]
fn cover_and_haze_rise_from_clear_to_overcast() {
    let [clear, scattered, overcast] = Weather::ALL;
    assert!(clear.cloud_cover() < scattered.cloud_cover());
    assert!(scattered.cloud_cover() < overcast.cloud_cover());
    assert!(clear.haze() < scattered.haze() && scattered.haze() < overcast.haze());
    assert!(
        Weather::ALL
            .iter()
            .all(|w| (0.0..=1.0).contains(&w.cloud_cover()) && (0.0..=1.0).contains(&w.haze()))
    );
}

#[test]
fn presets_save_as_camel_case_names() {
    assert_eq!(
        serde_json::to_value(Weather::ScatteredCloud).unwrap(),
        "scatteredCloud"
    );
}
