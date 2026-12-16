//! Unit tests for cutting a traced path into pieces.

use super::*;

/// Rules with a small run cost, as the fitter uses.
const RULES: SegmentRules = SegmentRules {
    run_penalty: 0.006,
    min_run_points: 4,
    min_corner_turn_rad: 0.035,
    merge_radius_ratio: 1.35,
    min_straight_m: 8.0,
};

/// A piece of `length_m` turning `turn_rad`, starting at point `start`.
fn piece(start: usize, length_m: f64, turn_rad: f64) -> Piece {
    Piece {
        start,
        length_m,
        turn_rad,
        heading_rad: 0.0,
    }
}

/// A path of 1 m steps along a straight of `a` metres, then a left arc of radius `r`
/// turning `turn` radians, then a straight of `b` metres.
fn straight_arc_straight(a: usize, r: f64, turn: f64, b: usize) -> Path {
    let arc = (r * turn).round() as usize;
    let mut headings = vec![0.0; a];
    headings.extend((0..arc).map(|i| turn * i as f64 / arc as f64));
    headings.extend(vec![turn; b + 1]);
    let mut points = vec![(0.0, 0.0)];
    for h in &headings[..headings.len() - 1] {
        let p = points[points.len() - 1];
        points.push((p.0 + h.cos(), p.1 + h.sin()));
    }
    Path {
        points,
        headings,
        step_m: 1.0,
    }
}

#[test]
fn a_piece_knows_if_it_is_straight_and_its_radius() {
    assert!(piece(0, 10.0, 0.0).is_straight());
    let corner = piece(0, 50.0, -0.5);
    assert!(!corner.is_straight());
    assert_eq!(corner.radius_m(), 100.0);
}

#[test]
fn sums_fit_a_line_exactly_and_measure_the_error() {
    let sums = Sums::new(&[1.0, 3.0, 5.0, 7.0, 0.0, 2.0]);
    let ((intercept, slope), error) = sums.line(0, 4);
    assert!((intercept - 1.0).abs() < 1e-12 && (slope - 2.0).abs() < 1e-12);
    assert!(error < 1e-9);
    // Two points that do not lie on the first line, and one point alone is flat.
    assert!(sums.line(2, 5).1 > 1.0);
    assert_eq!(sums.line(4, 5), ((0.0, 0.0), 0.0));
}

#[test]
fn run_starts_finds_the_corner() {
    let path = straight_arc_straight(100, 50.0, 1.0, 100);
    let starts = run_starts(&path.headings, RULES.run_penalty, RULES.min_run_points);
    assert_eq!(starts, vec![0, 100, 150]);
    // A path shorter than one run is one run.
    assert_eq!(run_starts(&[0.0, 0.1], 1.0, 4), vec![0]);
}

#[test]
fn cut_headings_meet_halfway_and_cover_both_ends() {
    let path = straight_arc_straight(100, 50.0, 1.0, 100);
    let cuts = cut_headings(&path.headings, &[0, 100, 150]);
    assert_eq!(cuts.len(), 4);
    assert!(cuts[0].abs() < 1e-9 && (cuts[3] - 1.0).abs() < 1e-9);
    assert!(cuts[1].abs() < 0.02 && (cuts[2] - 1.0).abs() < 0.03);
}

#[test]
fn read_pieces_carries_a_straight_s_turn_to_the_next_corner() {
    let path = straight_arc_straight(100, 50.0, 1.0, 100);
    let pieces = read_pieces(&path, &[0, 100, 150], &[0.0, 0.01, 1.0, 1.0], &RULES);
    assert!(pieces[0].is_straight() && pieces[2].is_straight());
    assert!(
        (pieces[1].turn_rad - 1.0).abs() < 1e-12,
        "the 0.01 is carried"
    );
    assert_eq!(
        pieces[2].length_m, 100.0,
        "the last piece runs to the last point"
    );
    // A leftover turn at the end goes on the last corner.
    let pieces = read_pieces(&path, &[0, 100, 150], &[0.0, 0.0, 1.0, 1.02], &RULES);
    assert!((pieces[1].turn_rad - 1.02).abs() < 1e-12);
}

#[test]
fn same_element_needs_the_same_kind_way_and_a_close_radius() {
    assert!(same_element(
        &piece(0, 5.0, 0.0),
        &piece(5, 9.0, 0.0),
        &RULES
    ));
    assert!(same_element(
        &piece(0, 50.0, 1.0),
        &piece(5, 60.0, 1.0),
        &RULES
    ));
    assert!(!same_element(
        &piece(0, 50.0, 1.0),
        &piece(5, 100.0, 1.0),
        &RULES
    ));
    assert!(!same_element(
        &piece(0, 50.0, 1.0),
        &piece(5, 50.0, -1.0),
        &RULES
    ));
    assert!(!same_element(
        &piece(0, 50.0, 0.0),
        &piece(5, 50.0, 1.0),
        &RULES
    ));
}

#[test]
fn join_neighbours_adds_lengths_and_turns() {
    let joined = join_neighbours(&[piece(0, 10.0, 0.0), piece(10, 20.0, 0.0)], &RULES);
    assert_eq!(joined, vec![piece(0, 30.0, 0.0)]);
}

#[test]
fn merge_pieces_folds_short_straights_and_rejoins_the_corners_they_split() {
    let pieces = [
        piece(0, 3.0, 0.0),
        piece(3, 40.0, 1.0),
        piece(43, 4.0, 0.0),
        piece(47, 40.0, 1.0),
        piece(87, 50.0, 0.0),
    ];
    let merged = merge_pieces(&pieces, &RULES);
    assert_eq!(merged.len(), 2);
    assert_eq!(merged[0].start, 0);
    assert!((merged[0].length_m - 87.0).abs() < 1e-12);
    assert!((merged[0].turn_rad - 2.0).abs() < 1e-12);
}

#[test]
fn segment_reads_straight_corner_straight() {
    let pieces = segment(&straight_arc_straight(100, 50.0, 1.0, 100), &RULES);
    assert_eq!(pieces.len(), 3);
    assert!((pieces[1].radius_m() - 50.0).abs() < 2.0);
}

#[test]
fn chain_headings_follow_the_turns() {
    let mut pieces = [
        piece(0, 10.0, 0.5),
        piece(10, 10.0, 0.0),
        piece(20, 10.0, -0.2),
    ];
    pieces[0].heading_rad = 1.0;
    chain_headings(&mut pieces);
    assert_eq!(pieces.map(|p| p.heading_rad), [1.0, 1.5, 1.5]);
    chain_headings(&mut []);
}

#[test]
fn a_run_is_never_longer_than_the_most_allowed() {
    let flat = vec![0.0; 2 * MAX_RUN_POINTS + 10];
    let starts = run_starts(&flat, 1.0, 4);
    assert!(
        starts.windows(2).all(|w| w[1] - w[0] <= MAX_RUN_POINTS),
        "{starts:?}"
    );
    assert!(flat.len() - starts[starts.len() - 1] <= MAX_RUN_POINTS);
}
