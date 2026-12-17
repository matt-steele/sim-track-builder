//! Unit tests for a seam's own hold, falloff and slope (T-228).
use super::tests::{hit, spec};
use super::*;
use crate::terrain::SeamShape;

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
