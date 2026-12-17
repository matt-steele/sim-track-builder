//! Unit tests for the parent module.
use super::*;

/// A point `rise` high at `t` across.
fn point(t: f64, rise: f64) -> ProfilePoint {
    ProfilePoint { t, rise }
}

#[test]
fn presets_make_editable_points() {
    // Flat has none, the ramp one at its peak, the hump a ring of samples.
    assert!(KerbProfile::Flat.points().is_empty());
    assert!(KerbProfile::Custom.points().is_empty());
    assert_eq!(KerbProfile::Ramp.points(), vec![point(RAMP_PEAK, 1.0)]);
    let hump = KerbProfile::Rounded.points();
    assert_eq!(hump.len(), HUMP_SAMPLES);
    assert!(check_points(&hump).is_ok());
    // The sampled hump follows the smooth one closely and peaks in the middle.
    let shape = KerbProfile::Rounded.shape();
    assert!((shape.rise(0.5) - 1.0).abs() < 0.01);
    assert!((shape.rise(0.3) - KerbProfile::Rounded.rise(0.3)).abs() < 0.01);
}

#[test]
fn the_ramp_preset_matches_the_analytic_ramp() {
    let shape = KerbProfile::Ramp.shape();
    for t in [0.0, 0.2, 0.5, RAMP_PEAK, 0.9, 1.0] {
        assert!(
            (shape.rise(t) - KerbProfile::Ramp.rise(t)).abs() < 1e-12,
            "{t}"
        );
    }
}

#[test]
fn a_shape_is_flush_at_both_edges_and_straight_between_points() {
    let shape = KerbShape::new(&[point(0.25, 1.0), point(0.5, 0.5)]);
    for t in [-1.0, 0.0, 1.0, 2.0] {
        assert_eq!(shape.rise(t), 0.0);
    }
    assert!((shape.rise(0.125) - 0.5).abs() < 1e-12);
    assert!((shape.rise(0.25) - 1.0).abs() < 1e-12);
    assert!((shape.rise(0.375) - 0.75).abs() < 1e-12);
    assert!((shape.rise(0.75) - 0.25).abs() < 1e-12);
    assert_eq!(shape.points().len(), 2);
    assert_eq!(shape.breaks().collect::<Vec<_>>(), vec![0.25, 0.5]);
}

#[test]
fn slope_is_the_line_slope_and_averages_at_a_bend() {
    let shape = KerbShape::new(&[point(0.5, 1.0)]);
    assert!((shape.slope(0.25) - 2.0).abs() < 1e-6);
    assert!((shape.slope(0.75) + 2.0).abs() < 1e-6);
    // At the peak the two slopes cancel.
    assert!(shape.slope(0.5).abs() < 1e-6);
    // A flat shape has none.
    assert_eq!(KerbShape::default().slope(0.5), 0.0);
}

#[test]
fn check_points_refuses_bad_points() {
    assert!(check_points(&[]).is_ok());
    assert!(check_points(&[point(0.3, 0.2), point(0.6, 1.0)]).is_ok());
    let too_many: Vec<_> = (1..=MAX_PROFILE_POINTS + 1)
        .map(|i| point(i as f64 / 20.0, 0.5))
        .collect();
    let bad: [Vec<ProfilePoint>; 6] = [
        too_many,
        vec![point(0.0, 0.5)],
        vec![point(1.0, 0.5)],
        vec![point(0.5, 1.5)],
        vec![point(0.5, -0.1)],
        vec![point(0.6, 0.5), point(0.4, 0.5)],
    ];
    for points in bad {
        assert!(check_points(&points).is_err(), "{points:?}");
    }
    assert!(check_points(&[point(f64::NAN, 0.5)]).is_err());
}

#[test]
fn a_look_checks_its_points_and_saves_only_what_is_set() {
    assert!(KerbLook::default().check().is_ok());
    let bad = KerbLook {
        profile_points: Some(vec![point(2.0, 0.5)]),
        ..KerbLook::default()
    };
    assert!(bad.check().is_err());
    assert_eq!(serde_json::to_string(&KerbLook::default()).unwrap(), "{}");
    let set = KerbLook {
        profile_points: Some(vec![point(0.5, 1.0)]),
        ..KerbLook::default()
    };
    let json = serde_json::to_value(&set).unwrap();
    assert_eq!(json["profilePoints"][0]["rise"], 1.0);
    assert_eq!(serde_json::from_value::<KerbLook>(json).unwrap(), set);
}

#[test]
fn a_look_checks_its_ribs_and_a_shape_carries_them() {
    use crate::kerb::Ribs;
    let mut look = KerbLook {
        ribs: Some(Ribs::default()),
        ..KerbLook::default()
    };
    assert!(look.check().is_ok());
    look.ribs = Some(Ribs {
        height_m: 1.0,
        ..Ribs::default()
    });
    assert!(look.check().is_err());
    let shape = KerbShape::default().with_ribs(Some(Ribs::default()));
    assert_eq!(shape.ribs(), Some(Ribs::default()));
    assert_eq!(KerbShape::default().ribs(), None);
}

#[test]
fn a_shape_places_its_pattern_in_a_texture_slot() {
    use crate::kerb::KerbColours;
    let plain = KerbShape::default();
    // The default pattern in a one-slot texture: u in the middle half, v every 2 m.
    let [u, v] = plain.uv(0.5, 1.0);
    assert!((u - 0.5).abs() < 1e-6 && (v - 0.5).abs() < 1e-6);
    let [low, _] = plain.uv(0.0, 0.0);
    let [high, _] = plain.uv(1.0, 0.0);
    assert!((0.25 - low).abs() < 1e-6 && (0.75 - high).abs() < 1e-6);
    // Slot 1 of 2: the right half; a three-colour 0.5 m pattern repeats every 1.5 m.
    let own = KerbColours {
        colours: vec![[1, 2, 3]; 3],
        band_m: 0.5,
    };
    let shape = KerbShape::default().with_colours(Some(&own)).in_slot(1, 2);
    assert_eq!(shape.slot(), (1, 2));
    assert_eq!(shape.colours(), Some(&own));
    let [u, v] = shape.uv(0.5, 3.0);
    assert!((u - 0.75).abs() < 1e-6 && (v - 2.0).abs() < 1e-6);
}

#[test]
fn a_look_checks_its_colours() {
    use crate::kerb::KerbColours;
    let mut look = KerbLook {
        colours: Some(KerbColours::default()),
        ..KerbLook::default()
    };
    assert!(look.check().is_ok());
    look.colours = Some(KerbColours {
        band_m: 99.0,
        ..KerbColours::default()
    });
    assert!(look.check().is_err());
}
