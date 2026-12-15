//! Unit tests for circuit rows and sampling.

use super::*;

#[test]
fn maps_extended_rows_onto_the_lap() {
    assert_eq!(lap_row(0, 2, 5), 3);
    assert_eq!(lap_row(2, 2, 5), 0);
    assert_eq!(lap_row(8, 2, 5), 1);
    assert_eq!(loop_pad(1000), LOOP_PAD_ROWS);
    assert_eq!(loop_pad(11), 10);
    assert_eq!(
        wrap_values(&[10.0, 11.0, 12.0, 10.0], 2),
        vec![11.0, 12.0, 10.0, 11.0, 12.0, 10.0, 11.0, 12.0]
    );
}

#[test]
fn extends_distances_by_a_lap_each_way() {
    let rows = LineRows {
        x: vec![0.0, 1.0, 2.0],
        y: vec![0.0; 3],
        track_s: vec![0.0, 5.0, 10.0],
        offset: vec![1.0, 2.0, 1.0],
    };
    let wide = extend_rows(&rows, 1);
    assert_eq!(wide.track_s, vec![-5.0, 0.0, 5.0, 10.0, 15.0]);
    assert_eq!(wide.offset, vec![2.0, 1.0, 2.0, 1.0, 2.0]);
}

#[test]
fn fades_the_lap_start_into_the_middle_copy() {
    // Extended values: pad 2, period 4. The middle copy is all 1; the copy a lap on is all 3.
    let extended = [0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 3.0, 3.0, 0.0];
    let mut lap = [0.0; 5];
    keep_middle_lap(&extended, 2, &mut lap);
    assert_eq!(lap, [3.0, 2.0, 1.0, 1.0, 3.0]);
}

#[test]
fn samples_a_circle_that_meets_itself() {
    // Rows round a circle of radius 20 every 1/40 of a turn; the last repeats the first.
    let n = 40;
    let mut rows = LineRows::zeros(n + 1);
    for j in 0..=n {
        let a = std::f64::consts::TAU * (j % n) as f64 / n as f64;
        (rows.x[j], rows.y[j], rows.track_s[j]) = (20.0 * a.cos(), 20.0 * a.sin(), j as f64);
    }
    let (points, length) = sample_loop(&rows, 0.5);
    let (first, last) = (points[0], points[points.len() - 1]);
    assert!((length - std::f64::consts::TAU * 20.0).abs() < 1.0);
    assert_eq!(
        (last.x, last.y, last.curvature),
        (first.x, first.y, first.curvature)
    );
    assert_eq!((last.s, last.track_s), (length, n as f64));
    assert!((first.curvature - 0.05).abs() < 1e-3);
}
