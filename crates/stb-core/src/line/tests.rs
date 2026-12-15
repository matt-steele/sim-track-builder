//! Unit tests for the line module's row index and problem builder.

use super::*;

#[test]
fn maps_distances_to_rows() {
    let mut rows = LineRows::zeros(11);
    rows.track_s = (0..=10).map(|j| f64::from(j) * 2.0).collect();
    let index = RowIndex::of(&rows);
    assert_eq!((index.total, index.last), (20.0, 10));
    assert_eq!(index.nearest(5.0), 3);
    assert_eq!(index.nearest(-7.0), 0);
    assert_eq!(index.nearest(99.0), 10);
    assert_eq!(index.on_track(-1.1), None);
    // JavaScript rounds -0.5 up to 0, so a point half a row before the start still lands on row 0.
    assert_eq!(index.on_track(-1.0), Some(0));
    assert_eq!(index.on_track(-0.9), Some(0));
    assert_eq!(index.on_track(21.0), None);
}

#[test]
fn builds_centreline_rows_and_left_normals() {
    let poses = [
        Pose {
            x: 1.0,
            y: 2.0,
            heading: 0.0,
        },
        Pose {
            x: 3.0,
            y: 4.0,
            heading: std::f64::consts::FRAC_PI_2,
        },
    ];
    let p = problem_rows(&poses);
    assert_eq!((p.cx, p.cy), (vec![1.0, 3.0], vec![2.0, 4.0]));
    assert!((p.nx[0] - 0.0).abs() < 1e-12 && (p.ny[0] - 1.0).abs() < 1e-12);
    assert!((p.nx[1] + 1.0).abs() < 1e-12 && p.ny[1].abs() < 1e-12);
    assert!(p.bound.is_empty() && p.pins.is_empty());
}
