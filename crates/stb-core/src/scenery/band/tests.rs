//! Unit tests for the parent module.
use super::*;

/// A default band on the left of `e1`'s middle half.
fn band() -> TreeBand {
    TreeBand::new(
        "t1",
        Side::Left,
        Station::new("e1", 0.25),
        Station::new("e1", 0.75),
    )
}

#[test]
fn a_new_band_has_the_defaults_and_checks() {
    let b = band();
    assert_eq!(b.from_road_m, DEFAULT_FROM_ROAD_M);
    assert_eq!(b.depth_m, DEFAULT_DEPTH_M);
    assert_eq!(b.clear_m, DEFAULT_CLEAR_M);
    assert_eq!(b.mix, SpeciesMix::default());
    assert!(b.check().is_ok());
    // The default gap clears the unprotected gap, so a new band is safe as placed.
    const { assert!(DEFAULT_FROM_ROAD_M >= DEFAULT_CLEAR_M) };
}

/// An edit to a band and the field words its error names.
type Case = (fn(&mut TreeBand), &'static str);

#[test]
fn check_refuses_each_bad_number() {
    let cases: [Case; 7] = [
        (|b| b.from_road_m = -1.0, "gap from the road"),
        (|b| b.depth_m = MAX_DEPTH_M + 1.0, "depth"),
        (|b| b.density_per_ha = f64::NAN, "density"),
        (|b| b.min_spacing_m = 0.5, "spacing"),
        (|b| b.clear_m = 1.0, "unprotected gap"),
        (|b| b.height_scale = 3.0, "height scale"),
        (|b| b.depth_m = MIN_DEPTH_M - 0.1, "depth"),
    ];
    for (change, what) in cases {
        let mut b = band();
        change(&mut b);
        assert!(
            matches!(b.check(), Err(TreeError::OutOfRange(w, _)) if w == what),
            "{what}"
        );
    }
}

#[test]
fn check_refuses_bad_mixes_seeds_and_fractions() {
    let mut b = band();
    b.mix = SpeciesMix {
        broadleaf: 0.0,
        cypress: 0.0,
        pine: 0.0,
        shrub: 0.0,
    };
    assert_eq!(b.check(), Err(TreeError::BadMix));
    b.mix.pine = -1.0;
    assert_eq!(b.check(), Err(TreeError::BadMix));
    let mut b = band();
    b.seed = MAX_TREE_SEED + 1;
    assert_eq!(b.check(), Err(TreeError::BadSeed(MAX_TREE_SEED + 1)));
    let mut b = band();
    b.end.fraction = 1.5;
    assert_eq!(b.check(), Err(TreeError::BadFraction(1.5)));
}

#[test]
fn every_error_reads_as_a_sentence() {
    let errors = [
        TreeError::OutOfRange("depth", 0.0),
        TreeError::BadMix,
        TreeError::BadSeed(5),
        TreeError::BadFraction(2.0),
        TreeError::NoSuchElement("e9".into()),
        TreeError::Backwards,
        TreeError::TooShort(0.5),
    ];
    for e in errors {
        assert!(e.to_string().len() > 10, "{e:?}");
    }
}

#[test]
fn mix_weights_set_sum_and_pick_in_order() {
    let mut mix = SpeciesMix {
        broadleaf: 1.0,
        cypress: 0.0,
        pine: 1.0,
        shrub: 2.0,
    };
    assert_eq!(mix.total(), 4.0);
    assert_eq!(mix.pick(0.1), TreeSpecies::Broadleaf);
    assert_eq!(mix.pick(0.3), TreeSpecies::Pine);
    assert_eq!(mix.pick(0.9), TreeSpecies::Shrub);
    // The very top end goes to the last weighted species.
    assert_eq!(mix.pick(1.0), TreeSpecies::Shrub);
    mix.set_weight(TreeSpecies::Cypress, 4.0);
    assert_eq!(mix.weight(TreeSpecies::Cypress), 4.0);
    assert_eq!(mix.pick(0.3), TreeSpecies::Cypress);
    for s in TreeSpecies::ALL {
        mix.set_weight(s, 0.0);
    }
    assert_eq!(mix.pick(0.5), TreeSpecies::Broadleaf);
}

#[test]
fn reversing_swaps_ends_flips_the_side_and_round_trips() {
    let b = band();
    let r = b.reversed();
    assert_eq!(r.side, Side::Right);
    assert!((r.start.fraction - 0.25).abs() < 1e-12);
    assert!((r.end.fraction - 0.75).abs() < 1e-12);
    assert_eq!(r.reversed(), b);
    assert_eq!(b.stations().count(), 2);
}

#[test]
fn a_band_saves_with_camel_case_fields() {
    let text = serde_json::to_string(&band()).unwrap();
    for field in [
        "fromRoadM",
        "depthM",
        "densityPerHa",
        "minSpacingM",
        "clearM",
        "heightScale",
    ] {
        assert!(text.contains(field), "{field}");
    }
    let back: TreeBand = serde_json::from_str(&text).unwrap();
    assert_eq!(back, band());
}
