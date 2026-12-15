//! Unit tests for the parent module.
use super::*;

/// Tolerance for exact-arithmetic results.
const EPS: f64 = 1e-9;
/// Step for numerical slopes.
const STEP: f64 = 1e-5;

/// The mockup's sample: a level crest at 9 m and a level hollow at -4 m on a 1 m lap.
fn crest_and_hollow() -> MonotoneCubic {
    let knots = [
        (0.0, 0.0),
        (0.12, 0.0),
        (0.27, 9.0),
        (0.42, 9.0),
        (0.55, -4.0),
        (0.7, -4.0),
        (0.86, 0.0),
    ];
    MonotoneCubic::new(&knots, Ends::Periodic { period: 1.0 }).unwrap()
}

#[test]
fn passes_through_every_knot_in_any_order() {
    // Knots given out of order still come back exactly at their positions.
    let knots = [(5.0, 2.0), (0.0, 1.0), (12.0, -3.0), (20.0, 4.0)];
    for ends in [Ends::Clamped, Ends::Periodic { period: 30.0 }] {
        let c = MonotoneCubic::new(&knots, ends).unwrap();
        for (x, y) in knots {
            assert!((c.value(x) - y).abs() < EPS, "{ends:?} at {x}");
        }
    }
}

#[test]
fn never_overshoots_a_level_crest_or_hollow() {
    // Between two equal knots the curve is flat, and it never leaves the data's range.
    let c = crest_and_hollow();
    for k in 0..=1000 {
        let x = f64::from(k) / 1000.0;
        let y = c.value(x);
        assert!((-4.0 - EPS..=9.0 + EPS).contains(&y), "{y} at {x}");
        if (0.27..=0.42).contains(&x) {
            assert!((y - 9.0).abs() < EPS, "crest not level at {x}");
        }
    }
}

#[test]
fn slope_matches_the_numerical_derivative() {
    // The analytic slope agrees with a central difference everywhere inside.
    let c = crest_and_hollow();
    for k in 1..100 {
        let x = f64::from(k) / 100.0 + 0.003;
        let numeric = (c.value(x + STEP) - c.value(x - STEP)) / (2.0 * STEP);
        assert!((c.slope(x) - numeric).abs() < 1e-4, "at {x}");
    }
}

#[test]
fn periodic_curves_wrap_smoothly_across_the_seam() {
    // Values repeat every period, and the slope is continuous through the start.
    let c = crest_and_hollow();
    assert!((c.value(0.3) - c.value(1.3)).abs() < EPS);
    assert!((c.value(-0.1) - c.value(0.9)).abs() < EPS);
    let before = c.slope(1.0 - 1e-7);
    let after = c.slope(1e-7);
    assert!((before - after).abs() < 1e-4);
}

#[test]
fn clamped_curves_hold_the_end_values_and_arrive_level() {
    // Past the ends the value holds and the slope is zero; at the ends it is level too.
    let c = MonotoneCubic::new(&[(0.0, 1.0), (10.0, 5.0)], Ends::Clamped).unwrap();
    assert_eq!(c.value(-5.0), 1.0);
    assert_eq!(c.value(50.0), 5.0);
    assert_eq!(c.slope(-5.0), 0.0);
    assert_eq!(c.slope(50.0), 0.0);
    assert!(c.slope(0.0).abs() < EPS && c.slope(10.0).abs() < EPS);
    // Halfway up a two-point ramp is the midpoint, rising fastest there.
    assert!((c.value(5.0) - 3.0).abs() < EPS);
    assert!((c.slope(5.0) - 0.6).abs() < EPS);
}

#[test]
fn open_curves_keep_their_end_slopes_and_hold_beyond_them() {
    // Two knots make a straight line: the ends take the segment's slope.
    let line = MonotoneCubic::new(&[(-1.0, -0.04), (1.0, 0.04)], Ends::Open).unwrap();
    for u in [-1.0, -0.3, 0.0, 0.8, 1.0] {
        assert!((line.value(u) - 0.04 * u).abs() < EPS);
        assert!((line.slope(u) - 0.04).abs() < EPS);
    }
    // Beyond the ends the value holds and the curve is level.
    assert_eq!(line.value(3.0), 0.04);
    assert_eq!(line.slope(-3.0), 0.0);
    // A crown is level on top and still meets its edges at the edge secant.
    let crown = MonotoneCubic::new(&[(-1.0, -0.02), (0.0, 0.0), (1.0, -0.02)], Ends::Open).unwrap();
    assert!(crown.slope(0.0).abs() < EPS);
    assert!((crown.slope(-1.0) - 0.02).abs() < EPS);
    assert!(crown.value(-0.5) <= 0.0 && crown.value(-0.5) >= -0.02);
}

#[test]
fn one_knot_is_a_constant() {
    // With one knot there is nothing to interpolate.
    for ends in [Ends::Clamped, Ends::Open, Ends::Periodic { period: 100.0 }] {
        let c = MonotoneCubic::new(&[(40.0, 7.5)], ends).unwrap();
        assert_eq!(c.value(-3.0), 7.5);
        assert_eq!(c.value(99.0), 7.5);
        assert_eq!(c.slope(12.0), 0.0);
    }
}

#[test]
fn two_periodic_knots_make_a_smooth_loop() {
    // Up from 0 to 10 and back down, with both knots as the extremes.
    let c = MonotoneCubic::new(
        &[(0.0, 0.0), (50.0, 10.0)],
        Ends::Periodic { period: 100.0 },
    )
    .unwrap();
    assert!((c.value(25.0) - 5.0).abs() < EPS);
    assert!((c.value(75.0) - 5.0).abs() < EPS);
    assert!(c.slope(0.0).abs() < EPS && c.slope(50.0).abs() < EPS);
}

#[test]
fn refuses_unusable_knots() {
    // Every bad input has its own error and message.
    let lap = Ends::Periodic { period: 10.0 };
    assert_eq!(
        MonotoneCubic::new(&[], Ends::Clamped),
        Err(CurveError::Empty)
    );
    assert_eq!(
        MonotoneCubic::new(&[(f64::NAN, 1.0)], Ends::Clamped),
        Err(CurveError::NotFinite)
    );
    assert_eq!(
        MonotoneCubic::new(&[(1.0, f64::INFINITY)], Ends::Clamped),
        Err(CurveError::NotFinite)
    );
    assert_eq!(
        MonotoneCubic::new(&[(1.0, 1.0), (1.0, 2.0)], Ends::Clamped),
        Err(CurveError::Duplicate)
    );
    assert_eq!(
        MonotoneCubic::new(&[(10.0, 1.0)], lap),
        Err(CurveError::BadPeriod)
    );
    assert_eq!(
        MonotoneCubic::new(&[(-1.0, 1.0)], lap),
        Err(CurveError::BadPeriod)
    );
    assert_eq!(
        MonotoneCubic::new(&[(1.0, 1.0)], Ends::Periodic { period: 0.0 }),
        Err(CurveError::BadPeriod)
    );
    for (e, word) in [
        (CurveError::Empty, "at least"),
        (CurveError::NotFinite, "finite"),
        (CurveError::Duplicate, "same place"),
        (CurveError::BadPeriod, "one lap"),
    ] {
        assert!(e.to_string().contains(word));
    }
}

#[test]
fn internal_helpers_behave_at_the_edges() {
    // Padding copies two knots each way; a lone padded knot has no slopes to compute.
    let (xs, ys) = pad_periodic(&[(1.0, 5.0), (4.0, 6.0), (7.0, 7.0)], 10.0);
    assert_eq!(xs, vec![-6.0, -3.0, 1.0, 4.0, 7.0, 11.0, 14.0]);
    assert_eq!(ys, vec![6.0, 7.0, 5.0, 6.0, 7.0, 5.0, 6.0]);
    assert_eq!(knot_slopes(&[1.0], &[2.0], Ends::Clamped), vec![0.0]);
    // Locating clamps into the last segment, and only clamped curves have ends.
    let c = MonotoneCubic::new(&[(0.0, 0.0), (1.0, 1.0), (2.0, 0.0)], Ends::Clamped).unwrap();
    assert_eq!(c.locate(5.0), (1, 1.0, 1.0));
    assert!(c.beyond_held_ends(-0.1) && !c.beyond_held_ends(1.5));
    assert_eq!(
        sorted_knots(&[(2.0, 0.0), (1.0, 3.0)], Ends::Clamped),
        Ok(vec![(1.0, 3.0), (2.0, 0.0)])
    );
}
