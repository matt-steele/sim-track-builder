//! Unit tests for control rows and arc-length sampling.

use super::*;

/// Rows along the x axis every metre, `n` of them, on a straight line.
fn straight_rows(n: usize) -> LineRows {
    let mut rows = LineRows::zeros(n);
    for j in 0..n {
        (rows.x[j], rows.track_s[j], rows.offset[j]) = (j as f64, j as f64, 0.5);
    }
    rows
}

#[test]
fn measures_and_samples_a_straight_evenly() {
    let rows = straight_rows(11);
    let lengths = rows.arc_lengths();
    assert_eq!(lengths.len(), 10 * SUBSTEPS + 1);
    assert!((lengths[lengths.len() - 1] - 10.0).abs() < 1e-12);
    let (points, length) = rows.sample(0.3);
    assert!((length - 10.0).abs() < 1e-12);
    assert_eq!(points.len(), 35);
    for (i, p) in points.iter().enumerate() {
        assert!(
            (p.x - p.s).abs() < 1e-9 && (p.track_s - p.s).abs() < 1e-9,
            "point {i}"
        );
        assert!((p.offset_m - 0.5).abs() < 1e-12 && p.heading.abs() < 1e-12 && p.curvature == 0.0);
    }
}

#[test]
fn finds_the_parameter_at_an_arc_length() {
    let lengths = [0.0, 1.0, 3.0, 3.0];
    assert_eq!(parameter_at(&lengths, 0.5, 0), (0.5 / SUBSTEPS as f64, 0));
    assert_eq!(parameter_at(&lengths, 2.0, 0), (1.5 / SUBSTEPS as f64, 1));
    // Past the end the walk stops on the last interval, whose zero span gives its start.
    assert_eq!(parameter_at(&lengths, 9.0, 0), (2.0 / SUBSTEPS as f64, 2));
}

#[test]
fn keeps_heading_continuous_and_handles_a_standstill() {
    // Rows heading west: atan2 gives ±π, unwrapped toward the previous heading.
    let mut rows = straight_rows(4);
    rows.x = vec![0.0, -1.0, -2.0, -3.0];
    let p = rows.point_at(1.0, 1.0, Some(-3.0));
    assert!((p.heading + std::f64::consts::PI).abs() < 1e-12);
    // Rows that do not move have no tangent: curvature 0.
    rows.x = vec![0.0; 4];
    assert_eq!(rows.point_at(1.0, 0.0, None).curvature, 0.0);
}
