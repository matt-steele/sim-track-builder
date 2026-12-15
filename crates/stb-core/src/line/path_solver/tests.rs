//! Unit tests for the path solver: the line is the least-bend path through the points (LINE-2).

use super::*;
use crate::line::test_support::{layout, left, oval, straight};

/// Rows every metre along a layout's centreline, all on it, with a usable half width of 3 m.
fn rows_for(l: &Layout) -> (LineRows, Vec<f64>) {
    let n = l.length_m.ceil() as usize + 1;
    let mut rows = LineRows::zeros(n);
    for j in 0..n {
        let s = l.length_m * j as f64 / (n - 1) as f64;
        let p = l.track_at(s).pose;
        (rows.x[j], rows.y[j], rows.track_s[j]) = (p.x, p.y, s);
    }
    (rows, vec![3.0; n])
}

/// A placement point.
fn point(track_s: f64, offset_m: f64) -> PathPoint {
    PathPoint { track_s, offset_m }
}

/// A 40 m straight, a left corner and a 40 m straight.
fn track() -> Layout {
    layout(
        vec![straight(Some(40.0)), left(), straight(Some(40.0))],
        false,
    )
}

#[test]
fn passes_exactly_through_every_point_and_stays_inside() {
    let l = track();
    let (mut rows, usable) = rows_for(&l);
    let points = [
        point(20.0, -2.5),
        point(55.0, 2.9),
        point(90.0, -1.0),
        point(-3.0, 9.0),
    ];
    solve_path(&l, &mut rows, &usable, &points);
    let index = RowIndex::of(&rows);
    for p in &points[..3] {
        assert_eq!(rows.offset[index.nearest(p.track_s)], p.offset_m);
    }
    assert!(rows.offset.iter().all(|o| o.abs() <= 3.0 + 1e-9));
    // Positions match the offsets.
    let (x, y) = offset_point(&l.track_at(rows.track_s[40]).pose, rows.offset[40]);
    assert!((rows.x[40] - x).abs() < 1e-9 && (rows.y[40] - y).abs() < 1e-9);
}

#[test]
fn runs_straight_between_two_points_on_a_straight() {
    let l = layout(vec![straight(Some(60.0)), straight(Some(60.0))], false);
    let (mut rows, usable) = rows_for(&l);
    solve_path(
        &l,
        &mut rows,
        &usable,
        &[point(30.0, -2.0), point(90.0, 2.0)],
    );
    assert!(rows.offset[60].abs() < 0.01);
}

#[test]
fn moving_a_point_moves_the_line_through_its_new_place() {
    let l = track();
    let (mut base, usable) = rows_for(&l);
    solve_path(&l, &mut base, &usable, &[point(55.0, 2.0)]);
    let (mut moved, _) = rows_for(&l);
    solve_path(&l, &mut moved, &usable, &[point(55.0, -1.0)]);
    assert_eq!(moved.offset[RowIndex::of(&moved).nearest(55.0)], -1.0);
    assert!(moved.offset[50] < base.offset[50]);
}

#[test]
fn a_circuit_meets_itself_and_short_rows_are_left_alone() {
    let l = oval();
    let (mut rows, usable) = rows_for(&l);
    solve_path(
        &l,
        &mut rows,
        &usable,
        &[point(0.0, 2.0), point(100.0, -2.0)],
    );
    assert_eq!(rows.offset[0], 2.0);
    assert_eq!(rows.offset[rows.offset.len() - 1], rows.offset[0]);
    let mut short = LineRows::zeros(4);
    solve_path(&l, &mut short, &[3.0; 4], &[point(1.0, 2.0)]);
    assert_eq!(short, LineRows::zeros(4));
}

#[test]
fn weights_follow_the_line_spacing() {
    // On a straight with the line on the centreline, spacing equals the step: every weight is 1.
    let l = layout(vec![straight(Some(20.0))], false);
    let (rows, _) = rows_for(&l);
    let poses: Vec<_> = rows.track_s.iter().map(|&s| l.track_at(s).pose).collect();
    let weights = spacing_weights(&problem_rows(&poses), &rows.offset);
    assert!(weights.iter().all(|w| (w - 1.0).abs() < 1e-9));
}
