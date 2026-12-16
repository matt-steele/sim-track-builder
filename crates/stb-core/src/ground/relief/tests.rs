//! Unit tests for the parent module.
use super::*;

/// Heights of `relief` on a 200 by 200 grid of odd spacings (so no sample sits on a
/// lattice corner pattern).
fn samples(relief: &Relief) -> Vec<f64> {
    let mut heights = Vec::new();
    for i in 0..200_u32 {
        for j in 0..200_u32 {
            heights.push(relief.height_at((f64::from(i) * 13.7, f64::from(j) * -11.3)));
        }
    }
    heights
}

#[test]
fn check_accepts_the_defaults_and_names_each_bad_value() {
    // The defaults pass; each value out of range (or NaN) fails with its own message.
    assert_eq!(Relief::default().check(), Ok(()));
    let good = Relief::default();
    let bad = [
        Relief {
            seed: MAX_SEED + 1,
            ..good
        },
        Relief {
            height_m: -1.0,
            ..good
        },
        Relief {
            height_m: f64::NAN,
            ..good
        },
        Relief {
            feature_m: MIN_FEATURE_M - 1.0,
            ..good
        },
        Relief {
            feature_m: MAX_FEATURE_M + 1.0,
            ..good
        },
        Relief {
            roughness: MAX_ROUGHNESS + 0.1,
            ..good
        },
    ];
    let words = [
        "seed",
        "height",
        "height",
        "hill size",
        "hill size",
        "roughness",
    ];
    for (relief, word) in bad.iter().zip(words) {
        let message = relief.check().unwrap_err();
        assert!(message.contains(word), "{message}");
    }
}

#[test]
fn octaves_halve_down_to_the_finest_detail() {
    // 400 m hills: 400, 200, 100, 50, 25, 12.5 m layers (8 m is the finest allowed).
    assert_eq!(Relief::default().octaves(), MAX_OCTAVES);
    let small = Relief {
        feature_m: MIN_FEATURE_M,
        ..Relief::default()
    };
    // 50, 25, 12.5 m; 6.25 m would be finer than the grid draws.
    assert_eq!(small.octaves(), 3);
    let tiny = Relief {
        feature_m: MIN_DETAIL_M,
        ..Relief::default()
    };
    assert_eq!(tiny.octaves(), 1);
}

#[test]
fn heights_stay_within_the_bound_and_fill_most_of_the_height() {
    // Every sample is inside the bound; the spread is close to the asked height.
    let relief = Relief::default();
    let heights = samples(&relief);
    let low = heights.iter().copied().fold(f64::INFINITY, f64::min);
    let high = heights.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    assert!(low >= -relief.bound_m() && high <= relief.bound_m());
    let spread = high - low;
    assert!(
        spread > relief.height_m * 0.6 && spread < relief.height_m * 1.2,
        "{spread}"
    );
}

#[test]
fn the_same_settings_give_the_same_ground_and_another_seed_another() {
    // Deterministic for a seed, different for the next one.
    let relief = Relief::default();
    assert_eq!(samples(&relief), samples(&relief));
    let other = Relief {
        seed: relief.seed + 1,
        ..relief
    };
    assert_ne!(samples(&relief), samples(&other));
}

#[test]
fn a_zero_height_is_flat_and_height_scales_linearly() {
    // Height 0 gives a flat plane; doubling the height doubles every value.
    let flat = Relief {
        height_m: 0.0,
        ..Relief::default()
    };
    assert!(samples(&flat).iter().all(|h| *h == 0.0));
    let one = Relief::default();
    let two = Relief {
        height_m: one.height_m * 2.0,
        ..one
    };
    let p = (310.0, 77.0);
    assert!((two.height_at(p) - 2.0 * one.height_at(p)).abs() < 1e-9);
}

#[test]
fn relief_is_smooth_between_neighbouring_points() {
    // Over 0.5 m the default relief changes far less than an embankment's grade.
    let relief = Relief::default();
    for i in 0..500_u32 {
        let x = f64::from(i) * 3.1;
        let step = (relief.height_at((x + 0.5, 40.0)) - relief.height_at((x, 40.0))).abs();
        assert!(step < 0.25, "{step} at {x}");
    }
}

#[test]
fn rougher_relief_has_more_small_bumps() {
    // The roughest setting changes more from one 4 m step to the next than the smoothest.
    let wiggle = |roughness: f64| {
        let r = Relief {
            roughness,
            ..Relief::default()
        };
        (0..400_u32)
            .map(|i| f64::from(i) * 4.0)
            .map(|x| (r.height_at((x + 4.0, 9.0)) - r.height_at((x, 9.0))).abs())
            .sum::<f64>()
    };
    assert!(wiggle(MAX_ROUGHNESS) > wiggle(MIN_ROUGHNESS));
}

#[test]
fn serde_uses_camel_case_names() {
    // The save field names, and a round trip.
    let text = serde_json::to_string(&Relief::default()).unwrap();
    assert!(
        text.contains("\"heightM\"") && text.contains("\"featureM\""),
        "{text}"
    );
    let back: Relief = serde_json::from_str(&text).unwrap();
    assert_eq!(back, Relief::default());
}

#[test]
fn steepness_grows_with_height_roughness_and_narrower_hills() {
    // One layer: height over hill size. Rougher, taller or narrower is steeper.
    let smooth = Relief {
        roughness: 0.0,
        ..Relief::default()
    };
    assert!((smooth.steepness() - smooth.height_m / smooth.feature_m).abs() < 1e-12);
    let base = Relief::default();
    assert!(base.steepness() > smooth.steepness());
    let taller = Relief {
        height_m: base.height_m * 2.0,
        ..base
    };
    let narrower = Relief {
        feature_m: base.feature_m / 2.0,
        ..base
    };
    assert!(taller.steepness() > base.steepness());
    assert!(narrower.steepness() > base.steepness());
}

#[test]
fn check_refuses_relief_too_steep_for_its_hills() {
    // The tallest narrow, rough relief is refused, naming what to change.
    let cliff = Relief {
        feature_m: MIN_FEATURE_M,
        height_m: MAX_RELIEF_HEIGHT_M,
        roughness: MAX_ROUGHNESS,
        ..Relief::default()
    };
    assert!(cliff.check().unwrap_err().contains("too steep"));
}

/// The tallest relief with hills `feature_m` wide and the roughest setting that passes
/// the steepness check, to the nearest 0.1 m.
fn steepest_allowed(feature_m: f64) -> Relief {
    let mut r = Relief {
        feature_m,
        height_m: MAX_RELIEF_HEIGHT_M,
        roughness: MAX_ROUGHNESS,
        seed: 5,
    };
    while r.check().is_err() {
        r.height_m -= 0.1;
    }
    r
}

#[test]
fn the_steepest_allowed_relief_stays_under_a_one_to_one_grade() {
    // On the narrowest, default and widest hills: no 4 m step along either axis climbs
    // as much as 4 m.
    for feature_m in [MIN_FEATURE_M, DEFAULT_FEATURE_M, MAX_FEATURE_M] {
        let r = steepest_allowed(feature_m);
        let mut steepest: f64 = 0.0;
        for i in 0..300_u32 {
            for j in 0..60_u32 {
                let p = (f64::from(i) * 4.0, f64::from(j) * 17.0);
                let h = r.height_at(p);
                steepest = steepest
                    .max((r.height_at((p.0 + 4.0, p.1)) - h).abs() / 4.0)
                    .max((r.height_at((p.0, p.1 + 4.0)) - h).abs() / 4.0);
            }
        }
        assert!(steepest < 1.0, "{steepest} grade for {feature_m} m hills");
        eprintln!(
            "steepest {steepest} at {feature_m} m, height {}",
            r.height_m
        );
    }
}

#[test]
fn rotation_constants_are_a_unit_turn() {
    // The written-out cosine and sine make a unit vector at 0.6 rad.
    assert!((OCTAVE_TURN_COS.hypot(OCTAVE_TURN_SIN) - 1.0).abs() < 1e-15);
    assert!((OCTAVE_TURN_SIN.atan2(OCTAVE_TURN_COS) - 0.6).abs() < 1e-15);
}
