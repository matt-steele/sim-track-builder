//! Unit tests for the parent module.
use super::*;

/// Tolerance for exact-arithmetic results.
const EPS: f64 = 1e-12;

/// A 2% fall to the right: +0.02 at the left edge to −0.02 at the right.
fn falls_right() -> CrossProfile {
    let mut columns = [0.0; PROFILE_COLUMNS];
    for (j, h) in columns.iter_mut().enumerate() {
        *h = -0.02 * column_u(j);
    }
    CrossProfile::from_columns(columns)
}

#[test]
fn columns_run_edge_to_edge_through_the_centre() {
    // First at the left edge, last at the right, the middle one on the centreline.
    assert_eq!(column_u(0), -1.0);
    assert_eq!(column_u(PROFILE_COLUMNS - 1), 1.0);
    assert_eq!(column_u(CENTRE_COLUMN), 0.0);
}

#[test]
fn the_default_profile_is_flat() {
    // Approved choice 4: no slices, no change.
    let flat = CrossProfile::default();
    assert_eq!(flat, CrossProfile::FLAT);
    assert!(flat.is_flat());
    assert_eq!(flat.columns(), &[0.0; PROFILE_COLUMNS]);
    assert!(!falls_right().is_flat());
}

#[test]
fn values_and_slopes_follow_the_columns_and_hold_beyond_the_edges() {
    // A straight fall: exact anywhere, held past the edges.
    let p = falls_right();
    for u in [-1.0, -0.37, 0.0, 0.5, 1.0] {
        assert!((p.value(u) + 0.02 * u).abs() < EPS);
        assert!((p.slope(u) + 0.02).abs() < EPS);
    }
    assert!((p.value(-4.0) - 0.02).abs() < EPS);
    assert_eq!(p.slope(1.5), 0.0);
    assert_eq!(p.slope(-1.5), 0.0);
}

#[test]
fn heights_are_metres_from_the_mean_half_width() {
    // 2% of a 6 m half-width is 12 cm at each edge; the centre is level.
    let p = falls_right();
    assert!((p.height_at(6.0, 6.0, 6.0) - 0.12).abs() < EPS);
    assert!((p.height_at(-6.0, 6.0, 6.0) + 0.12).abs() < EPS);
    assert!(p.height_at(0.0, 6.0, 6.0).abs() < EPS);
    // The slope is rise per metre towards the left: +2%.
    assert!((p.slope_at(3.0, 6.0, 6.0) - 0.02).abs() < EPS);
    // Uneven sides: each edge is still the edge column, scaled by the mean half-width (5 m).
    assert!((p.height_at(4.0, 4.0, 6.0) - 0.1).abs() < EPS);
    assert!((p.height_at(-6.0, 4.0, 6.0) + 0.1).abs() < EPS);
    assert!((p.slope_at(2.0, 4.0, 6.0) - 0.02 * 5.0 / 4.0).abs() < EPS);
    // A zero-width side is all edge and has no slope.
    assert!((p.height_at(-1.0, 4.0, 0.0) + 0.04).abs() < EPS);
    assert_eq!(p.slope_at(-1.0, 4.0, 0.0), 0.0);
}

#[test]
fn recentring_and_blending_work_column_by_column() {
    // A raised copy recentres back to the original; halfway is the mean of each column.
    let p = falls_right();
    let raised = CrossProfile::from_columns(p.columns().map(|h| h + 0.05));
    let back = raised.recentred();
    for (a, b) in back.columns().iter().zip(p.columns()) {
        assert!((a - b).abs() < EPS);
    }
    let half = CrossProfile::FLAT.lerp(&p, 0.5);
    assert!((half.value(-1.0) - 0.01).abs() < EPS);
    assert_eq!(CrossProfile::FLAT.lerp(&p, 1.0), p);
}

#[test]
fn slopes_are_smoothed_between_columns() {
    // A kink at the centre column: slopes ease through it rather than jumping.
    let mut columns = [0.0; PROFILE_COLUMNS];
    for (j, h) in columns.iter_mut().enumerate() {
        *h = -0.02 * column_u(j).abs();
    }
    let crown = CrossProfile::from_columns(columns);
    assert!(crown.slope(0.0).abs() < EPS);
    assert!((crown.slope(-0.5) - 0.02).abs() < EPS);
    let step = 2.0 / (PROFILE_COLUMNS - 1) as f64;
    let halfway = crown.slope(step / 2.0);
    assert!(halfway < 0.0 && halfway > -0.02);
    // The edge columns use their one neighbour.
    assert!((crown.column_slope(0) - 0.02).abs() < EPS);
    assert!((crown.column_slope(PROFILE_COLUMNS - 1) + 0.02).abs() < EPS);
}

#[test]
fn locating_clamps_into_the_last_segment() {
    // The right edge belongs to the last segment, at its far end.
    assert_eq!(CrossProfile::locate(1.0), (PROFILE_COLUMNS - 2, 1.0));
    assert_eq!(CrossProfile::locate(-2.0), (0, 0.0));
    assert_eq!(CrossProfile::across(-3.0, 6.0, 6.0), (0.5, 6.0));
}
