//! Unit tests for the parent module.
use serde_json::json;

use super::*;

/// A default kerb `id` on the left of `e1`, from a quarter to three quarters along.
fn kerb(id: &str) -> Kerb {
    Kerb {
        id: id.to_owned(),
        side: Side::Left,
        start: Station::new("e1", 0.25),
        end: Station::new("e1", 0.75),
        width_m: DEFAULT_WIDTH_M,
        height_m: DEFAULT_HEIGHT_M,
        profile: DEFAULT_PROFILE,
        look: crate::kerb::KerbLook::default(),
    }
}

#[test]
fn profiles_have_names_labels_and_round_trip() {
    // Every profile reads back from its name and has a label.
    for profile in KerbProfile::ALL {
        assert_eq!(KerbProfile::from_name(profile.name()), Some(profile));
        assert!(!profile.label().is_empty());
    }
    assert_eq!(KerbProfile::from_name("square"), None);
}

#[test]
fn every_profile_is_flush_at_both_edges() {
    // Flush with the road at the inner edge and at the road edge, so seams are kept.
    for profile in KerbProfile::ALL {
        assert!(profile.rise(0.0).abs() < 1e-12, "{profile:?}");
        assert!(profile.rise(1.0).abs() < 1e-12, "{profile:?}");
        // Out-of-range t is held to the edges.
        assert!(profile.rise(-1.0).abs() < 1e-12);
        assert!(profile.rise(2.0).abs() < 1e-12);
    }
}

#[test]
fn profiles_rise_to_their_tops() {
    // Flat never rises; rounded peaks in the middle; ramp peaks at RAMP_PEAK.
    assert_eq!(KerbProfile::Flat.rise(0.5), 0.0);
    assert!((KerbProfile::Rounded.rise(0.5) - 1.0).abs() < 1e-12);
    assert!((KerbProfile::Ramp.rise(RAMP_PEAK) - 1.0).abs() < 1e-12);
    assert!((KerbProfile::Ramp.rise(RAMP_PEAK / 2.0) - 0.5).abs() < 1e-12);
}

#[test]
fn slopes_match_the_rise() {
    // A central difference of the rise matches the slope away from the ramp's peak.
    let h = 1e-6;
    for profile in KerbProfile::ALL {
        for t in [0.1, 0.3, 0.5, 0.9] {
            let numeric = (profile.rise(t + h) - profile.rise(t - h)) / (2.0 * h);
            assert!(
                (numeric - profile.slope(t)).abs() < 1e-4,
                "{profile:?} at {t}"
            );
        }
    }
}

#[test]
fn check_accepts_defaults_and_refuses_bad_numbers() {
    assert!(kerb("k1").check().is_ok());
    let cases: [fn(&mut Kerb); 5] = [
        |k| k.width_m = MIN_WIDTH_M / 2.0,
        |k| k.width_m = f64::NAN,
        |k| k.height_m = MAX_HEIGHT_M * 2.0,
        |k| k.height_m = -0.01,
        |k| k.end.fraction = 1.5,
    ];
    for change in cases {
        let mut bad = kerb("k1");
        change(&mut bad);
        assert!(bad.check().is_err(), "{bad:?}");
    }
}

#[test]
fn reversed_keeps_the_kerb_on_the_ground() {
    let mut k = kerb("k1");
    k.end = Station::new("e2", 0.5);
    let r = k.reversed();
    assert_eq!(r.side, Side::Right);
    assert_eq!(r.start, Station::new("e2", 0.5));
    assert_eq!(r.end, Station::new("e1", 0.75));
    assert_eq!(r.width_m, k.width_m);
    // Twice is the original (these fractions flip exactly).
    assert_eq!(r.reversed(), k);
    assert_eq!(k.stations().count(), 2);
}

#[test]
fn check_kerbs_refuses_repeats_and_too_many() {
    assert!(check_kerbs(&[kerb("k1"), kerb("k2")]).is_ok());
    assert!(check_kerbs(&[kerb("k1"), kerb("k1")]).is_err());
    let many: Vec<Kerb> = (0..=MAX_KERBS).map(|i| kerb(&format!("k{i}"))).collect();
    assert!(check_kerbs(&many).is_err());
    let mut bad = kerb("k3");
    bad.width_m = 0.0;
    assert!(check_kerbs(&[bad]).is_err());
}

#[test]
fn kerbs_save_as_camel_case_json() {
    // The save field names and the lowercase enums.
    let value = serde_json::to_value(kerb("k1")).expect("serialises");
    assert_eq!(
        value,
        json!({
            "id": "k1", "side": "left",
            "start": {"element": "e1", "fraction": 0.25},
            "end": {"element": "e1", "fraction": 0.75},
            "widthM": DEFAULT_WIDTH_M, "heightM": DEFAULT_HEIGHT_M, "profile": "rounded"
        })
    );
    let back: Kerb = serde_json::from_value(value).expect("reads back");
    assert_eq!(back, kerb("k1"));
}

#[test]
fn a_kerb_uses_its_preset_until_its_points_are_edited() {
    let mut k = kerb("k1");
    assert_eq!(k.shape(), KerbProfile::Rounded.shape());
    // Edited points win over the preset and are saved as `profilePoints`.
    k.look.profile_points = Some(vec![crate::kerb::ProfilePoint { t: 0.5, rise: 1.0 }]);
    assert_eq!(k.shape().points().len(), 1);
    let value = serde_json::to_value(&k).expect("serialises");
    assert_eq!(value["profilePoints"][0]["t"], 0.5);
    let back: Kerb = serde_json::from_value(value).expect("reads back");
    assert_eq!(back, k);
    // Points out of range fail the kerb's check.
    k.look.profile_points = Some(vec![crate::kerb::ProfilePoint { t: 2.0, rise: 1.0 }]);
    assert!(k.check().is_err());
}

#[test]
fn the_custom_profile_has_a_name_and_label() {
    assert_eq!(KerbProfile::from_name("custom"), Some(KerbProfile::Custom));
    assert_eq!(KerbProfile::Custom.rise(0.5), 0.0);
    assert_eq!(KerbProfile::Custom.slope(0.5), 0.0);
}

#[test]
fn a_track_may_use_a_limited_number_of_colour_patterns() {
    use crate::kerb::{KerbColours, MAX_SCHEMES};
    let with_band = |i: usize| {
        let mut k = kerb(&format!("k{i}"));
        k.look.colours = Some(KerbColours {
            band_m: 0.2 + i as f64 * 0.1,
            ..KerbColours::default()
        });
        k
    };
    // The default pattern is always one of them, so seven custom ones fit.
    let fits: Vec<Kerb> = (0..MAX_SCHEMES - 1).map(with_band).collect();
    assert!(check_kerbs(&fits).is_ok());
    let too_many: Vec<Kerb> = (0..MAX_SCHEMES).map(with_band).collect();
    assert!(check_kerbs(&too_many).is_err());
}
