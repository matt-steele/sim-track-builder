//! Unit tests for the parent module.
use super::*;

/// 2 m shoulder, 20 m blend, widening to 100 m at a 0.6 grade.
fn spec() -> BlendSpec {
    BlendSpec {
        shoulder_m: 2.0,
        blend_m: 20.0,
        max_blend_m: DEFAULT_MAX_BLEND_M,
        max_slope: DEFAULT_MAX_SLOPE,
    }
}

/// The height at a point with natural ground 0 m and the given `(distance, height)` seams.
fn height(spec: &BlendSpec, seams: &[(f64, f64)]) -> f64 {
    let mut acc = BlendAccumulator::default();
    for &(d, h) in seams {
        acc.add(spec, d, h, 0.0);
    }
    acc.height(0.0)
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
    acc.add(&s, 0.0, 7.0, 1.0);
    acc.add(&s, 1.0, 100.0, 1.0);
    assert_eq!(acc.height(1.0), 7.0);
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
    };
    let at = |y: f64| height(&s, &[(y, 30.0), (100.0 - y, 60.0)]);
    assert!((at(50.0) - 45.0 * s.strength(50.0, 200.0)).abs() < 1e-9);
    let third = at(100.0 / 3.0);
    let expected = (30.0 * 2.0 / 3.0 + 60.0 / 3.0) * s.strength(100.0 / 3.0, 200.0);
    assert!((third - expected).abs() < 2.0, "{third} vs {expected}");
}
