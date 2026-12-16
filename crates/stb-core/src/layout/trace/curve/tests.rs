//! Unit tests for the traced path.

use super::*;

/// Clicks on a circle of `radius` round the origin, `count` of them, anticlockwise.
fn circle(radius: f64, count: usize) -> Vec<PlanPoint> {
    (0..count)
        .map(|i| {
            let a = TAU * i as f64 / count as f64;
            (radius * a.cos(), radius * a.sin())
        })
        .collect()
}

#[test]
fn distance_is_euclidean() {
    assert_eq!(distance((0.0, 0.0), (3.0, 4.0)), 5.0);
}

#[test]
fn knot_gap_is_the_square_root_of_the_chord_and_never_zero() {
    assert!((knot_gap((0.0, 0.0), (4.0, 0.0)) - 2.0).abs() < 1e-12);
    assert!(knot_gap((1.0, 1.0), (1.0, 1.0)) > 0.0);
}

#[test]
fn lerp_at_blends_by_knot() {
    assert_eq!(
        lerp_at((0.0, 0.0), (10.0, 20.0), 1.0, 3.0, 2.0),
        (5.0, 10.0)
    );
}

#[test]
fn catmull_rom_passes_through_its_middle_points() {
    let p = [(0.0, 0.0), (10.0, 0.0), (20.0, 5.0), (30.0, 5.0)];
    let start = catmull_rom(p, 0.0);
    let end = catmull_rom(p, 1.0);
    assert!(distance(start, p[1]) < 1e-9 && distance(end, p[2]) < 1e-9);
    // Points on a line stay on it.
    let line = [(0.0, 0.0), (1.0, 0.0), (3.0, 0.0), (6.0, 0.0)];
    assert!(catmull_rom(line, 0.4).1.abs() < 1e-12);
}

#[test]
fn span_controls_wrap_a_closed_path_and_mirror_an_open_one() {
    let clicks = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)];
    assert_eq!(span_controls(&clicks, 0, true)[0], (10.0, 10.0));
    assert_eq!(span_controls(&clicks, 2, true)[3], (10.0, 0.0));
    assert_eq!(span_controls(&clicks, 0, false)[0], (-10.0, 0.0));
    assert_eq!(span_controls(&clicks, 1, false)[3], (10.0, 20.0));
}

#[test]
fn dense_spline_runs_through_every_click_and_a_closed_one_comes_back() {
    let clicks = circle(50.0, 12);
    let open = dense_spline(&clicks, false);
    assert_eq!(open[0], clicks[0]);
    assert!(distance(open[open.len() - 1], clicks[11]) < 1e-9);
    let closed = dense_spline(&clicks, true);
    assert!(distance(closed[closed.len() - 1], clicks[0]) < 1e-9);
    // The spline stays close to the circle the clicks are on.
    assert!(
        closed
            .iter()
            .all(|&p| (distance(p, (0.0, 0.0)) - 50.0).abs() < 0.5)
    );
}

#[test]
fn resample_spaces_points_evenly_and_keeps_both_ends() {
    let line = [(0.0, 0.0), (3.0, 0.0), (10.0, 0.0)];
    let (points, step) = resample(&line, 2.0);
    assert_eq!(step, 2.0);
    assert_eq!(points.len(), 6);
    assert_eq!(points[0], (0.0, 0.0));
    assert_eq!(points[5], (10.0, 0.0));
    assert!(
        points
            .windows(2)
            .all(|w| (distance(w[0], w[1]) - 2.0).abs() < 1e-9)
    );
}

#[test]
fn headings_unwrap_round_a_full_turn() {
    let mut points = circle(30.0, 64);
    points.push(points[0]);
    let h = headings(&points);
    assert!(h.windows(2).all(|w| w[1] >= w[0]));
    assert!((h[h.len() - 1] - h[0] - TAU).abs() < 0.2);
}

#[test]
fn wrap_brings_angles_into_one_turn() {
    assert!((wrap(3.0 * PI / 2.0) + PI / 2.0).abs() < 1e-12);
    assert!((wrap(-3.0 * PI / 2.0) - PI / 2.0).abs() < 1e-12);
    assert_eq!(wrap(0.5), 0.5);
}

#[test]
fn trace_path_on_a_circle_has_the_circle_s_length_and_turn() {
    let path = trace_path(&circle(40.0, 16), true, 1.0);
    let length = path.step_m * (path.points.len() - 1) as f64;
    assert!((length - TAU * 40.0).abs() < 1.0, "{length}");
    assert!((path.step_m - 1.0).abs() < 0.01);
    assert_eq!(path.headings.len(), path.points.len());
}

#[test]
fn median_spacing_is_the_typical_gap() {
    assert_eq!(median_spacing(&[(0.0, 0.0)]), 0.0);
    assert_eq!(
        median_spacing(&[(0.0, 0.0), (2.0, 0.0), (4.0, 0.0), (50.0, 0.0)]),
        2.0
    );
}

#[test]
fn thin_clicks_averages_dense_runs_and_keeps_sparse_clicks() {
    let dense = [
        (0.0, 1.0),
        (2.0, -1.0),
        (4.0, 1.0),
        (6.0, -1.0),
        (20.0, 0.0),
    ];
    assert_eq!(thin_clicks(&dense, 12.0), vec![(3.0, 0.0), (20.0, 0.0)]);
    let sparse = [(0.0, 0.0), (20.0, 0.0), (40.0, 0.0)];
    assert_eq!(thin_clicks(&sparse, 12.0), sparse.to_vec());
}
