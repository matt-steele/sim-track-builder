//! Unit tests for refining a trace.

use std::f64::consts::FRAC_PI_2;

use super::*;

/// A piece of `length_m` turning `turn_rad` from heading `heading_rad`, starting at point `start`.
fn piece(start: usize, length_m: f64, turn_rad: f64, heading_rad: f64) -> Piece {
    Piece {
        start,
        length_m,
        turn_rad,
        heading_rad,
    }
}

#[test]
fn reach_is_a_line_or_an_arc_per_metre() {
    assert_eq!(reach(&piece(0, 10.0, 0.0, 0.0), 0.0, 0.5), (0.5, 0.0));
    // A quarter turn left from east, radius 1: one east and one north.
    let r = reach(&piece(0, 10.0, FRAC_PI_2, 0.0), 0.0, 1.0);
    assert!((r.0 - 1.0).abs() < 1e-12 && (r.1 - 1.0).abs() < 1e-12);
    // Right is the mirror.
    let r = reach(&piece(0, 10.0, -FRAC_PI_2, 0.0), 0.0, 1.0);
    assert!((r.0 - 1.0).abs() < 1e-12 && (r.1 + 1.0).abs() < 1e-12);
}

#[test]
fn size_of_is_length_or_radius() {
    assert_eq!(size_of(&piece(0, 10.0, 0.0, 0.0)), 10.0);
    assert_eq!(size_of(&piece(0, 10.0, 0.5, 0.0)), 20.0);
}

#[test]
fn solve_inverts_a_positive_definite_system_and_refuses_others() {
    let x = solve(vec![vec![4.0, 2.0], vec![2.0, 3.0]], vec![2.0, 5.0]).expect("solves");
    assert!((x[0] + 0.5).abs() < 1e-12 && (x[1] - 2.0).abs() < 1e-12);
    assert!(solve(vec![vec![0.0]], vec![1.0]).is_none());
}

#[test]
fn normal_add_sums_weighted_rows() {
    let mut normal = Normal {
        m: vec![vec![0.0; 2]; 2],
        rhs: vec![0.0; 2],
    };
    normal.add(&[(0, 1.0), (1, 2.0)], 3.0, 2.0);
    assert_eq!(normal.m, vec![vec![2.0, 4.0], vec![4.0, 8.0]]);
    assert_eq!(normal.rhs, vec![6.0, 12.0]);
}

#[test]
fn rows_at_cover_the_start_every_piece_before_and_part_of_this_one() {
    let pieces = [piece(0, 10.0, 0.0, 0.0), piece(10, 10.0, 0.0, FRAC_PI_2)];
    let headings = [0.0, FRAC_PI_2];
    let [x, y] = rows_at(&pieces, &headings, 1, 0.5);
    assert_eq!(x[0], (0, 1.0));
    assert_eq!(x[1], (2, 1.0));
    assert!((y[2].1 - 0.5).abs() < 1e-12);
}

#[test]
fn refine_finds_the_true_lengths_of_an_l() {
    // The path: 30 m east then 20 m north; the pieces start with wrong lengths.
    let mut points: Vec<(f64, f64)> = (0..=30).map(|i| (f64::from(i), 0.0)).collect();
    points.extend((1..=20).map(|i| (30.0, f64::from(i))));
    let path = Path {
        headings: vec![0.0; points.len()],
        points,
        step_m: 1.0,
    };
    let mut pieces = [piece(0, 30.0, 0.0, 0.0), piece(30, 20.0, 0.0, FRAC_PI_2)];
    pieces[0].length_m = 30.0;
    let start = refine(&path, &mut pieces, false);
    assert!(start.0.abs() < 0.5 && start.1.abs() < 0.5);
    assert!((pieces[0].length_m - 30.0).abs() < 1.0);
    assert!((pieces[1].length_m - 20.0).abs() < 1.0);
}
