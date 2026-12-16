//! Unit tests for the pavement seams.

use super::*;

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
fn seams_keep_their_order_and_their_spacing() {
    for index in -20..20 {
        let gap = seam_at(index + 1) - seam_at(index);
        assert!(
            gap >= SEAM_SPACING_M - 2.0 * SEAM_JITTER_M - 1e-9,
            "{index}"
        );
        assert!(
            gap <= SEAM_SPACING_M + 2.0 * SEAM_JITTER_M + 1e-9,
            "{index}"
        );
    }
}

#[test]
fn a_seam_is_darkest_at_its_centre_and_gone_past_its_width() {
    for index in 0..10 {
        let at = seam_at(index);
        assert!((seam_darkness(at) - SEAM_DARKNESS).abs() < 1e-9, "{index}");
        let half = seam_darkness(at + SEAM_HALF_WIDTH_M / 2.0);
        assert!((half - SEAM_DARKNESS / 2.0).abs() < 1e-9, "{index}");
        assert!(seam_darkness(at + SEAM_HALF_WIDTH_M * 1.01) < 1e-9);
    }
}

#[test]
fn most_of_the_road_has_no_seam() {
    // Halfway between two seams there is nothing.
    let mid = f64::midpoint(seam_at(3), seam_at(4));
    assert_eq!(seam_darkness(mid), 0.0);
}

#[test]
fn seams_also_run_behind_the_start_line() {
    // A negative distance (the closing seam of a lap) still finds seams.
    assert!((seam_darkness(seam_at(-2)) - SEAM_DARKNESS).abs() < 1e-9);
}
