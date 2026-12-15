//! Unit tests for the parent module.
use super::*;
use crate::ground::BoundaryPoint;
use crate::layout::Station;

/// The gaps between neighbouring points of `plan`, metres along.
fn gaps(plan: &BandPlan) -> Vec<f64> {
    plan.points.windows(2).map(|w| w[1].0 - w[0].0).collect()
}

#[test]
fn a_long_band_ramps_out_over_its_width_then_keeps_points_at_most_the_spacing_apart() {
    let plan = plan_band(100.0, 200.0, 6.0).unwrap();
    assert_eq!((plan.start_s, plan.end_s), (100.0, 200.0));
    // 45 degree ends: the first and last points sit a width in from the anchors.
    assert_eq!(plan.points.first().unwrap().0, 106.0);
    assert_eq!(plan.points.last().unwrap().0, 194.0);
    assert!(plan.points.iter().all(|&(_, out)| out == 6.0));
    // 88 m of level band at no more than 8 m: 11 even gaps.
    let gaps = gaps(&plan);
    assert_eq!(gaps.len(), 11);
    assert!(gaps.iter().all(|g| (g - 8.0).abs() < 1e-9));
}

#[test]
fn a_short_band_keeps_its_ramps_to_a_third_each_and_has_two_points() {
    let plan = plan_band(0.0, 9.0, 6.0).unwrap();
    assert_eq!(plan.points, vec![(3.0, 6.0), (6.0, 6.0)]);
    // The shortest allowed band still plans.
    assert_eq!(
        plan_band(5.0, 5.0 + MIN_SPAN_M, 1.0).unwrap().points.len(),
        2
    );
}

#[test]
fn a_very_long_band_stays_within_the_point_limit() {
    let plan = plan_band(0.0, 5_000.0, 10.0).unwrap();
    assert_eq!(plan.points.len(), MAX_POINTS);
    let gaps = gaps(&plan);
    assert!(gaps.iter().all(|g| *g > BAND_POINT_SPACING_M));
}

#[test]
fn a_band_may_run_past_the_lap_length() {
    // On a circuit the editor unwraps the end past the start line; the plan keeps it.
    let plan = plan_band(990.0, 1_030.0, 4.0).unwrap();
    assert_eq!(plan.end_s, 1_030.0);
    assert_eq!(plan.points.last().unwrap().0, 1_026.0);
}

#[test]
fn short_backwards_or_badly_sized_bands_are_refused() {
    assert_eq!(plan_band(10.0, 11.0, 6.0), Err(AreaError::TooShort));
    assert_eq!(plan_band(50.0, 10.0, 6.0), Err(AreaError::TooShort));
    assert_eq!(
        plan_band(0.0, 50.0, MIN_OFFSET_M / 2.0),
        Err(AreaError::BadNumber)
    );
    assert_eq!(
        plan_band(0.0, 50.0, MAX_OFFSET_M + 1.0),
        Err(AreaError::BadNumber)
    );
    assert_eq!(plan_band(0.0, 50.0, f64::NAN), Err(AreaError::BadNumber));
    assert_eq!(plan_band(f64::NAN, 50.0, 6.0), Err(AreaError::BadNumber));
    assert_eq!(
        plan_band(0.0, f64::INFINITY, 6.0),
        Err(AreaError::BadNumber)
    );
}

#[test]
fn point_gaps_keeps_at_least_one_gap_and_at_most_the_point_limit() {
    assert_eq!(point_gaps(0.0), 1);
    assert_eq!(point_gaps(8.0), 1);
    assert_eq!(point_gaps(8.5), 2);
    assert_eq!(point_gaps(1.0e6), MAX_POINTS - 1);
}

#[test]
fn even_width_sets_every_point_out_the_same_and_keeps_places_and_heights() {
    let mut points: Vec<BoundaryPoint> = [(0.2, 3.0, 1.0), (0.6, 12.0, -0.5)]
        .into_iter()
        .map(|(fraction, offset_m, height_offset_m)| BoundaryPoint {
            at: Station::new("e1", fraction),
            offset_m,
            height_offset_m,
        })
        .collect();
    even_width(&mut points, 7.5).unwrap();
    assert!(points.iter().all(|p| p.offset_m == 7.5));
    assert_eq!(points[0].at, Station::new("e1", 0.2));
    assert_eq!(points[1].height_offset_m, -0.5);
    // A width out of range changes nothing.
    assert_eq!(even_width(&mut points, 0.0), Err(AreaError::BadNumber));
    assert!(points.iter().all(|p| p.offset_m == 7.5));
}
