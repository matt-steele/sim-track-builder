//! Unit tests for the pavement seams.

use super::*;

/// The distances from each seam of `plan` to the next, for the `count` seams from 0.
fn gaps(plan: &SeamPlan, count: i64) -> Vec<f64> {
    (0..count).map(|k| plan.at(k + 1) - plan.at(k)).collect()
}

#[test]
fn scatter_is_deterministic_and_within_range() {
    for index in -50..50 {
        let value = scatter(index);
        assert_eq!(value, scatter(index));
        assert!((-1.0..=1.0).contains(&value), "{index}: {value}");
    }
    // Different seams get different nudges.
    assert_ne!(scatter(1), scatter(2));
}

#[test]
fn an_open_road_keeps_the_wanted_spacing_and_order() {
    let plan = SeamPlan::open();
    let slack = 2.0 * SEAM_JITTER_SHARE * SEAM_SPACING_M;
    for gap in gaps(&plan, 40) {
        assert!(gap >= SEAM_SPACING_M - slack - 1e-9, "{gap}");
        assert!(gap <= SEAM_SPACING_M + slack + 1e-9, "{gap}");
    }
}

#[test]
fn a_lap_holds_a_whole_number_of_seams_evenly() {
    // 1,000 m is 41.67 wanted gaps: 42 seams, 23.81 m apart on the grid.
    let plan = SeamPlan::closed(1000.0);
    assert_eq!(plan.lap, Some((1000.0, 42)));
    assert!((plan.spacing_m - 1000.0 / 42.0).abs() < 1e-12);
    // Every gap, the one across the start line included, is within the same bounds.
    let slack = 2.0 * SEAM_JITTER_SHARE * plan.spacing_m;
    for gap in gaps(&plan, 84) {
        assert!(gap >= plan.spacing_m - slack - 1e-9, "{gap}");
        assert!(gap <= plan.spacing_m + slack + 1e-9, "{gap}");
    }
}

#[test]
fn a_lap_repeats_after_its_length() {
    // Seam 42 is seam 0 a lap on, and the darkness repeats lap for lap.
    let plan = SeamPlan::closed(1000.0);
    assert!((plan.at(42) - plan.at(0) - 1000.0).abs() < 1e-9);
    assert!((plan.at(-1) - plan.at(41) + 1000.0).abs() < 1e-9);
    for along in [0.0, 3.3, 500.0, 997.0] {
        let wrapped = plan.darkness(along + 1000.0);
        assert!((plan.darkness(along) - wrapped).abs() < 1e-9, "{along}");
    }
}

#[test]
fn seams_join_up_at_the_start_line() {
    // Both sides of the start line show the seams the plan places there.
    let plan = SeamPlan::closed(900.0);
    let before = plan.at(-1);
    let after = plan.at(0);
    assert!(before < 0.0 || after > 0.0);
    for place in [before, after] {
        let along = place.rem_euclid(900.0);
        assert!(
            (plan.darkness(along) - SEAM_DARKNESS).abs() < 1e-9,
            "{place}"
        );
    }
}

#[test]
fn a_very_short_lap_still_has_one_seam() {
    let plan = SeamPlan::closed(5.0);
    assert_eq!(plan.lap, Some((5.0, 1)));
    assert!((plan.at(1) - plan.at(0) - 5.0).abs() < 1e-9);
}

#[test]
fn a_lap_without_a_length_is_open() {
    for length in [0.0, -3.0, f64::NAN, f64::INFINITY] {
        assert_eq!(SeamPlan::closed(length), SeamPlan::open());
    }
}

#[test]
fn a_seam_is_darkest_at_its_centre_and_gone_past_its_width() {
    for plan in [SeamPlan::open(), SeamPlan::closed(1000.0)] {
        for index in 0..10 {
            let at = plan.at(index);
            assert!((plan.darkness(at) - SEAM_DARKNESS).abs() < 1e-9, "{index}");
            let half = plan.darkness(at + SEAM_HALF_WIDTH_M / 2.0);
            assert!((half - SEAM_DARKNESS / 2.0).abs() < 1e-9, "{index}");
            assert!(plan.darkness(at + SEAM_HALF_WIDTH_M * 1.01) < 1e-9);
        }
    }
}

#[test]
fn most_of_the_road_has_no_seam() {
    // Halfway between two seams there is nothing.
    let plan = SeamPlan::open();
    let mid = f64::midpoint(plan.at(3), plan.at(4));
    assert_eq!(plan.darkness(mid), 0.0);
}

#[test]
fn an_open_road_has_seams_behind_its_start_too() {
    // A negative distance still finds seams.
    let plan = SeamPlan::open();
    assert!((plan.darkness(plan.at(-2)) - SEAM_DARKNESS).abs() < 1e-9);
}
