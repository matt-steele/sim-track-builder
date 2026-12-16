//! Unit tests for the parent module.
use super::*;
use crate::ground::{CurvePoint, Landform};

/// A curve through (`x`, `z`, height) points with a `top_m` flat top and `falloff_m`.
fn curve(points: &[(f64, f64, f64)], top_m: f64, falloff_m: f64) -> TerrainCurve {
    TerrainCurve {
        id: "c1".to_owned(),
        points: points
            .iter()
            .map(|&(x, z, height_m)| CurvePoint { x, z, height_m })
            .collect(),
        top_width_m: top_m,
        falloff_m,
    }
}

/// A straight ridge along world X from 0 to 200 m, 10 m high at the start and 20 m at the end.
fn ridge() -> CurveShape {
    CurveShape::new(&curve(&[(0.0, 0.0, 10.0), (200.0, 0.0, 20.0)], 10.0, 40.0))
}

#[test]
fn plan_boxes_hold_their_points_and_margin() {
    // The box round two points grown by 1 m holds both corners and nothing past them.
    let b = PlanBox::round(&[(0.0, 0.0), (10.0, 5.0)], 1.0);
    assert!(b.contains((-1.0, -1.0)) && b.contains((11.0, 6.0)));
    assert!(!b.contains((11.1, 0.0)) && !b.contains((0.0, -1.1)));
}

#[test]
fn nearest_on_clamps_to_the_ends() {
    // Beside the middle, past each end, and on a segment of no length.
    assert_eq!(nearest_on((0.0, 0.0), (10.0, 0.0), (4.0, 3.0)), (3.0, 0.4));
    assert_eq!(nearest_on((0.0, 0.0), (10.0, 0.0), (13.0, 4.0)), (5.0, 1.0));
    assert_eq!(nearest_on((0.0, 0.0), (10.0, 0.0), (-3.0, 4.0)), (5.0, 0.0));
    assert_eq!(nearest_on((1.0, 1.0), (1.0, 1.0), (4.0, 5.0)), (5.0, 0.0));
}

#[test]
fn heights_ease_between_the_points_without_overshooting() {
    // Two points: a straight grade. Three: through each, never past them.
    let r = ridge();
    assert!((r.bump_at((100.0, 0.0)) - 15.0).abs() < 1e-6);
    let wave = CurveShape::new(&curve(
        &[(0.0, 0.0, 0.0), (50.0, 0.0, 8.0), (100.0, 0.0, 8.0)],
        0.0,
        40.0,
    ));
    // At a point where the grade changes the softened weighting reads a little lower.
    assert!((wave.bump_at((50.0, 0.0)) - 8.0).abs() < 0.05);
    assert!(wave.heights.iter().all(|h| (0.0..=8.0 + 1e-9).contains(h)));
    assert!((wave.bump_at((75.0, 0.0)) - 8.0).abs() < 0.02);
}

#[test]
fn sample_heights_fall_back_to_the_first_height_for_points_in_one_place() {
    // Unchecked points in one place cannot make a cubic; the first height is used.
    let c = curve(&[(5.0, 5.0, 3.0), (5.0, 5.0, 9.0)], 0.0, 40.0);
    let line = vec![(5.0, -5.0), (5.0, -5.0)];
    assert_eq!(sample_heights(&c, &line, &[0, 1]), vec![3.0, 3.0]);
    let empty = curve(&[], 0.0, 40.0);
    assert_eq!(sample_heights(&empty, &[(0.0, 0.0)], &[]), vec![0.0]);
}

#[test]
fn the_cross_profile_holds_the_top_then_falls_off() {
    // Full height across the flat top, half at the falloff's middle, nothing past it.
    let r = ridge();
    let h = r.bump_at((100.0, 0.0));
    assert!((r.bump_at((100.0, 5.0)) - h).abs() < 1e-6);
    assert!((r.bump_at((100.0, -25.0)) - h / 2.0).abs() < 1e-6);
    assert_eq!(r.bump_at((100.0, 45.0)), 0.0);
    assert_eq!(r.profile(5.0), 1.0);
    assert_eq!(r.profile(100.0), 0.0);
}

#[test]
fn the_ends_round_off_and_far_points_add_nothing() {
    // Past the end the profile carries on round it; well outside the box nothing.
    let r = CurveShape::new(&curve(&[(0.0, 0.0, 10.0), (200.0, 0.0, 10.0)], 10.0, 40.0));
    assert!((r.bump_at((-25.0, 0.0)) - 5.0).abs() < 1e-6);
    assert_eq!(r.bump_at((-100.0, 0.0)), 0.0);
    assert_eq!(r.bump_at((5_000.0, 5_000.0)), 0.0);
}

#[test]
fn a_single_point_is_a_round_bump() {
    // One point raises the land like a terrain point with a flat top.
    let dot = CurveShape::new(&curve(&[(0.0, 0.0, 6.0)], 0.0, 40.0));
    assert_eq!(dot.bump_at((0.0, 0.0)), 6.0);
    assert!((dot.bump_at((20.0, 0.0)) - 3.0).abs() < 1e-6);
    assert!((dot.bump_at((0.0, 20.0)) - 3.0).abs() < 1e-6);
}

#[test]
fn raises_and_sinks_of_one_curve_blend_without_steps() {
    // A curve from a 6 m raise to a 6 m sink: at the middle the land is level, and the
    // bump never jumps between neighbouring nodes.
    let c = CurveShape::new(&curve(&[(0.0, 0.0, 6.0), (100.0, 0.0, -6.0)], 0.0, 30.0));
    assert!(c.bump_at((50.0, 0.0)).abs() < 1e-6);
    let mut last = c.bump_at((-40.0, 10.0));
    for i in 1..=180 {
        let now = c.bump_at((-40.0 + f64::from(i), 10.0));
        assert!((now - last).abs() < 0.5, "step at {i}: {last} to {now}");
        last = now;
    }
    assert_eq!(c.height_range(), (-6.0, 6.0));
}

#[test]
fn a_curve_doubling_back_blends_between_its_legs() {
    // A hairpin, one leg 10 m and the other 2 m, about 20 m apart (the legs bow a little
    // towards the bend): across the gap the land eases from one to the other, no step.
    let hairpin = CurveShape::new(&curve(
        &[
            (0.0, 0.0, 10.0),
            (100.0, 0.0, 10.0),
            (100.0, -20.0, 2.0),
            (0.0, -20.0, 2.0),
        ],
        0.0,
        40.0,
    ));
    let across: Vec<f64> = (0..=40)
        .map(|i| hairpin.bump_at((40.0, f64::from(i) * 0.5)))
        .collect();
    assert!((across[0] - 10.0).abs() < 0.2 && (across[40] - 2.0).abs() < 0.2);
    assert!(across.windows(2).all(|w| (w[1] - w[0]).abs() < 1.0));
}

#[test]
fn a_curve_meeting_itself_at_two_heights_makes_a_slope_not_a_wall() {
    // A loop from 10 m back round to -10 m, its ends 2 m apart: across the meeting the
    // land changes over several metres, never more than 3 m per metre.
    let looped = CurveShape::new(&curve(
        &[
            (0.0, 0.0, 10.0),
            (100.0, 0.0, 10.0),
            (100.0, 100.0, 0.0),
            (0.0, 100.0, -10.0),
            (0.0, 2.0, -10.0),
        ],
        0.0,
        40.0,
    ));
    let across: Vec<f64> = (0..=40)
        .map(|i| looped.bump_at((0.0, 10.0 - f64::from(i) * 0.5)))
        .collect();
    let steepest = across
        .windows(2)
        .map(|w| (w[1] - w[0]).abs() / 0.5)
        .fold(0.0, f64::max);
    assert!(steepest < 3.0, "{steepest} m per metre: {across:?}");
}

#[test]
fn a_long_curve_is_boxed_in_runs() {
    // A 1 km line needs many boxes, and a node beside its far end still sees it.
    let long = CurveShape::new(&curve(&[(0.0, 0.0, 4.0), (1_000.0, 0.0, 4.0)], 0.0, 20.0));
    assert!(long.boxes.len() > 10);
    assert!((long.bump_at((990.0, 0.0)) - 4.0).abs() < 1e-9);
    assert_eq!(long.bump_at((500.0, 30.0)), 0.0);
}

#[test]
fn the_land_adds_curves_to_its_points() {
    // Height and range of a land with one curve and no points.
    let ridge = curve(&[(0.0, 0.0, 10.0), (200.0, 0.0, 10.0)], 0.0, 40.0);
    let land = Landform::with_curves(&[], std::slice::from_ref(&ridge));
    assert!((land.height_at((100.0, 0.0)) - 10.0).abs() < 1e-9);
    let (low, high) = land.height_range();
    assert!(low == 0.0 && (high - 10.0).abs() < 1e-9);
    assert_eq!(Landform::new(&[]).curves.len(), 0);
}
