//! Unit tests for the parent module.
use super::*;
use crate::terrain::shape::SeamShape;

/// 2 m shoulder, 20 m blend, widening to 100 m at a 0.6 grade.
fn spec() -> BlendSpec {
    BlendSpec {
        shoulder_m: 2.0,
        blend_m: 20.0,
        max_blend_m: DEFAULT_MAX_BLEND_M,
        max_slope: DEFAULT_MAX_SLOPE,
        // Off, so these tests see each seam's own fading blend (see `fill`'s tests).
        gap_fill_m: 0.0,
    }
}

/// A seam `distance_m` away at `height_m`, straight ahead along +X, 4 m long.
fn hit(distance_m: f64, height_m: f64) -> SeamHit {
    SeamHit {
        distance_m,
        height_m,
        toward: (1.0, 0.0),
        length_m: 4.0,
        facing: 1.0,
        shape: None,
        slope: 0.0,
    }
}

/// The height at a point with natural ground 0 m and the given `(distance, height)` seams.
fn height(spec: &BlendSpec, seams: &[(f64, f64)]) -> f64 {
    let mut acc = BlendAccumulator::default();
    for &(d, h) in seams {
        acc.add(spec, &hit(d, h), 0.0);
    }
    acc.height(spec, 0.0)
}

#[test]
fn reach_covers_the_widest_blend() {
    assert_eq!(spec().reach_m(), 102.0);
    let fixed = BlendSpec {
        max_blend_m: 0.0,
        ..spec()
    };
    assert_eq!(fixed.reach_m(), 22.0);
}

#[test]
fn width_grows_with_the_offset_within_its_limits() {
    let s = spec();
    // A small offset keeps the narrowest blend; a big one widens to keep 0.6 grade.
    assert_eq!(s.width_for(1.0), 20.0);
    assert!((s.width_for(20.0) - 50.0).abs() < 1e-9);
    assert!((s.width_for(-20.0) - 50.0).abs() < 1e-9);
    // Capped at the widest.
    assert_eq!(s.width_for(500.0), 100.0);
    // Widening off: no slope limit, a max below the blend, or a zero blend.
    for off in [
        BlendSpec {
            max_slope: 0.0,
            ..s
        },
        BlendSpec {
            max_blend_m: 10.0,
            ..s
        },
        BlendSpec { blend_m: 0.0, ..s },
    ] {
        assert_eq!(off.width_for(500.0), off.blend_m);
    }
}

#[test]
fn one_seam_holds_the_shoulder_then_eases_to_natural() {
    let s = spec();
    // A 4 m offset keeps the narrowest (20 m) blend.
    assert_eq!(height(&s, &[(0.0, 4.0)]), 4.0);
    assert_eq!(height(&s, &[(2.0, 4.0)]), 4.0);
    assert!((height(&s, &[(12.0, 4.0)]) - 2.0).abs() < 1e-12);
    assert_eq!(height(&s, &[(22.0, 4.0)]), 0.0);
    // No seam: the natural height.
    assert_eq!(height(&s, &[]), 0.0);
}

#[test]
fn a_tall_seam_gets_a_gentler_embankment_than_the_narrow_blend() {
    // 40 m up: the blend widens to 100 m, so 20 m past the shoulder it has lost far
    // less than the narrow blend (which would be at 0).
    let s = spec();
    assert!(height(&s, &[(22.0, 40.0)]) > 30.0);
    let narrow = BlendSpec {
        max_slope: 0.0,
        ..s
    };
    assert_eq!(height(&narrow, &[(22.0, 40.0)]), 0.0);
    // The steepest grade stays near the limit.
    let step = 0.1;
    let mut worst: f64 = 0.0;
    let mut d = 2.0;
    while d < 100.0 {
        let drop = height(&s, &[(d, 40.0)]) - height(&s, &[(d + step, 40.0)]);
        worst = worst.max(drop / step);
        d += step;
    }
    assert!(worst <= 0.61, "grade {worst}");
}

#[test]
fn a_zero_blend_steps_at_the_shoulder() {
    let s = BlendSpec {
        blend_m: 0.0,
        ..spec()
    };
    assert_eq!(height(&s, &[(1.0, 10.0)]), 10.0);
    assert_eq!(height(&s, &[(3.0, 10.0)]), 0.0);
}

#[test]
fn the_nearest_seam_dominates_but_a_second_blends_in() {
    let s = spec();
    // Right beside a high seam, a low one 20 m further barely matters.
    let near = height(&s, &[(1.0, 10.0), (21.0, 0.0)]);
    assert!((near - 10.0).abs() < 0.01, "{near}");
    // Halfway between two equal-distance seams the heights average.
    let narrow = BlendSpec {
        max_slope: 0.0,
        ..s
    };
    let mid = height(&narrow, &[(5.0, 10.0), (5.0, 20.0)]);
    assert!((mid - 15.0 * narrow.strength(5.0, 20.0)).abs() < 1e-9);
}

#[test]
fn the_height_is_continuous_between_two_seams_at_different_heights() {
    // Seams at x = 0 (10 m) and x = 40 (30 m): no step anywhere between them.
    let s = spec();
    let at = |x: f64| height(&s, &[(x.abs(), 10.0), ((40.0 - x).abs(), 30.0)]);
    let mut previous = at(0.001);
    let mut x = 0.05;
    while x < 39.99 {
        let now = at(x);
        assert!((now - previous).abs() < 0.2, "step at {x}");
        previous = now;
        x += 0.05;
    }
    assert!((at(0.001) - 10.0).abs() < 0.05 && (at(39.999) - 30.0).abs() < 0.05);
}

#[test]
fn a_point_on_a_seam_takes_its_height_exactly() {
    let s = spec();
    let mut acc = BlendAccumulator::default();
    acc.add(&s, &hit(0.0, 7.0), 1.0);
    acc.add(&s, &hit(1.0, 100.0), 1.0);
    assert_eq!(acc.height(&s, 1.0), 7.0);
}

#[test]
fn between_two_parallel_seams_far_from_both_the_height_is_a_straight_line() {
    // 100 m apart, 30 and 60 m up, narrow-blend-free (max slope off, wide blend): at the
    // middle the height is the mean, and a third of the way it is a third of the rise.
    let s = BlendSpec {
        shoulder_m: 2.0,
        blend_m: 200.0,
        max_blend_m: 0.0,
        max_slope: 0.0,
        gap_fill_m: 0.0,
    };
    let at = |y: f64| height(&s, &[(y, 30.0), (100.0 - y, 60.0)]);
    assert!((at(50.0) - 45.0 * s.strength(50.0, 200.0)).abs() < 1e-9);
    let third = at(100.0 / 3.0);
    let expected = (30.0 * 2.0 / 3.0 + 60.0 / 3.0) * s.strength(100.0 / 3.0, 200.0);
    assert!((third - expected).abs() < 2.0, "{third} vs {expected}");
}

#[test]
fn a_spec_is_valid_only_with_usable_bounded_numbers() {
    assert!(spec().is_valid());
    for bad in [
        BlendSpec {
            blend_m: 0.0,
            ..spec()
        },
        BlendSpec {
            shoulder_m: -1.0,
            ..spec()
        },
        BlendSpec {
            max_slope: f64::NAN,
            ..spec()
        },
        BlendSpec {
            max_blend_m: 1e6,
            ..spec()
        },
        BlendSpec {
            max_blend_m: f64::INFINITY,
            ..spec()
        },
    ] {
        assert!(!bad.is_valid());
    }
    assert_eq!(
        BlendSpec {
            max_blend_m: 1e6,
            ..spec()
        }
        .capped()
        .max_blend_m,
        MAX_BLEND_LIMIT_M
    );
    assert_eq!(spec().capped(), spec());
}

#[test]
fn reach_for_a_seam_follows_its_height_above_the_ground() {
    let s = spec();
    // Level with the ground: the narrowest reach. 40 m up: the widest.
    assert_eq!(s.reach_for((0.0, 0.0), (0.0, 0.0)), 22.0);
    assert_eq!(s.reach_for((0.0, 40.0), (0.0, 0.0)), 102.0);
    // Hills in the natural ground count too (a road 30 m below a 30 m hill).
    assert!(s.reach_for((0.0, 0.0), (0.0, 30.0)) > 22.0);
}

#[test]
fn strength_is_one_in_the_shoulder_and_fades_to_zero() {
    let s = spec();
    assert_eq!(s.strength(1.0, 20.0), 1.0);
    assert!((s.strength(12.0, 20.0) - 0.5).abs() < 1e-12);
    assert_eq!(s.strength(30.0, 20.0), 0.0);
    assert_eq!(s.strength(2.0, 0.0), 1.0);
    assert_eq!(s.strength(2.5, 0.0), 0.0);
}

#[test]
fn weighted_sums_give_the_distance_weighted_mean() {
    let mut w = Weighted::default();
    assert_eq!(
        w,
        Weighted {
            weight: 0.0,
            offset: 0.0
        }
    );
    // Equal distances and strengths: the plain mean. Half the strength: half the pull.
    w.add(1.0, 2.0, 10.0, 1);
    w.add(1.0, 2.0, 20.0, 1);
    assert!((w.mean() - 15.0).abs() < 1e-12);
    w.add(0.5, 1.0, 30.0, 2);
    assert!((w.weight - (0.5 + 0.5 + 0.5)).abs() < 1e-12);
    assert!((w.mean() - (5.0 + 10.0 + 15.0) / 1.5).abs() < 1e-12);
}

#[test]
fn a_fresh_accumulator_leaves_the_natural_height() {
    let acc = BlendAccumulator::default();
    assert_eq!(acc.nearest_m, f64::INFINITY);
    assert_eq!(acc.height(&spec(), 3.5), 3.5);
}

#[test]
fn faded_offset_holds_the_shoulder_and_fades_with_strength() {
    // No seams: no offset. In the shoulder of a seam 5 m up: the whole 5 m.
    let spec = spec();
    assert!(BlendAccumulator::default().faded_offset().abs() < 1e-12);
    let mut near = BlendAccumulator::default();
    near.add(&spec, &hit(1.0, 5.0), 0.0);
    assert!((near.faded_offset() - 5.0).abs() < 1e-9);
    // Halfway out the blend the offset is part way down; past its reach it is gone.
    let mut mid = BlendAccumulator::default();
    mid.add(&spec, &hit(12.0, 5.0), 0.0);
    let part = mid.faded_offset();
    assert!(part > 0.0 && part < 5.0, "{part}");
    let mut far = BlendAccumulator::default();
    far.add(&spec, &hit(500.0, 5.0), 0.0);
    assert!(far.faded_offset().abs() < 1e-12);
}

#[test]
fn a_seam_with_its_own_shape_holds_then_slopes_exactly_that_far() {
    // A seam 4 m up with a 10 m hold and 20 m falloff, over ground at 0 m.
    let s = spec();
    let shape = SeamShape {
        hold_m: 10.0,
        falloff_m: 20.0,
    };
    let at = |d: f64| {
        let mut acc = BlendAccumulator::default();
        acc.add(
            &s,
            &SeamHit {
                shape: Some(shape),
                ..hit(d, 4.0)
            },
            0.0,
        );
        acc.height(&s, 0.0)
    };
    assert!((at(5.0) - 4.0).abs() < 1e-9);
    assert!((at(10.0) - 4.0).abs() < 1e-9);
    assert!((at(20.0) - 2.0).abs() < 1e-9);
    assert!(at(30.0).abs() < 1e-9);
    // It does not widen to keep a gentle bank, however steep: the user chose the look.
    let steep = SeamHit {
        shape: Some(shape),
        ..hit(10.0, 40.0)
    };
    let mut acc = BlendAccumulator::default();
    acc.add(&s, &steep, 0.0);
    assert!((acc.height(&s, 0.0) - 40.0).abs() < 1e-9);
}

#[test]
fn a_shaped_cliff_has_no_slope_at_all() {
    let s = spec();
    let cliff = SeamShape {
        hold_m: 0.0,
        falloff_m: 0.0,
    };
    let mut acc = BlendAccumulator::default();
    acc.add(
        &s,
        &SeamHit {
            shape: Some(cliff),
            ..hit(0.5, 4.0)
        },
        0.0,
    );
    assert_eq!(acc.height(&s, 0.0), 0.0);
}

#[test]
fn the_nearest_seams_own_hold_decides_the_crossfade() {
    // Two shaped seams: the nearer's 30 m hold keeps the sharp weighting out to there.
    let s = spec();
    let long = SeamShape {
        hold_m: 30.0,
        falloff_m: 10.0,
    };
    let mut acc = BlendAccumulator::default();
    acc.add(
        &s,
        &SeamHit {
            shape: Some(long),
            ..hit(25.0, 4.0)
        },
        0.0,
    );
    assert_eq!(acc.nearest_shoulder_m, 30.0);
    // A plain seam records the spec's shoulder instead.
    let mut plain = BlendAccumulator::default();
    plain.add(&s, &hit(5.0, 4.0), 0.0);
    assert_eq!(plain.nearest_shoulder_m, s.shoulder_m);
}

#[test]
fn a_shaped_seam_carries_its_slope_outward_over_the_hold_only() {
    // A seam 4 m up whose road rises 10 % outward, held 10 m then eased out over 20 m.
    let s = spec();
    let shape = SeamShape {
        hold_m: 10.0,
        falloff_m: 20.0,
    };
    let at = |d: f64| {
        let mut acc = BlendAccumulator::default();
        let seam = SeamHit {
            shape: Some(shape),
            slope: 0.1,
            ..hit(d, 4.0)
        };
        acc.add(&s, &seam, 0.0);
        acc.height(&s, 0.0)
    };
    // Along the tangent over the hold: 4 m plus 10 % of the distance.
    assert!((at(5.0) - 4.5).abs() < 1e-9);
    assert!((at(10.0) - 5.0).abs() < 1e-9);
    // Past it the 5 m offset only eases out, so half-way through the falloff it is 2.5 m.
    assert!((at(20.0) - 2.5).abs() < 1e-9);
    // A seam with no shape ignores the slope.
    let mut plain = BlendAccumulator::default();
    plain.add(
        &s,
        &SeamHit {
            slope: 0.1,
            ..hit(1.0, 4.0)
        },
        0.0,
    );
    assert!((plain.height(&s, 0.0) - 4.0).abs() < 1e-9);
}
