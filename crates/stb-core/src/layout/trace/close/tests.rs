//! Unit tests for closing a traced lap.

use super::*;
use crate::layout::{
    ApexType, CornerSpec, Pose, StraightSpec, TurnDirection, tightness_for_radius,
};

/// Rules as the fitter uses.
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

/// A 10 m wide straight of `length_m`.
fn straight(length_m: f64) -> ElementSpec {
    ElementSpec::Straight(StraightSpec {
        width_m: 10.0,
        length_m: Some(length_m),
    })
}

/// A 10 m wide left corner of radius 20 m turning 90°.
fn quarter() -> ElementSpec {
    ElementSpec::Corner(CornerSpec {
        width_m: 10.0,
        direction: TurnDirection::Left,
        tightness: tightness_for_radius(10.0, 20.0),
        turn_deg: 90.0,
        radius_change: 0.0,
        width_change: 0.0,
        apex_type: ApexType::Single,
    })
}

#[test]
fn the_lap_starts_on_its_longest_straight_and_the_seam_is_joined() {
    let pieces = [
        piece(0, 30.0, 0.0),
        piece(30, 60.0, 3.0),
        piece(90, 200.0, 0.0),
        piece(290, 60.0, 3.28),
        piece(350, 20.0, 0.0),
    ];
    let lap = start_on_longest_straight(&pieces, &RULES);
    assert_eq!(lap.len(), 4);
    assert_eq!(lap[0].start, 90);
    // The two halves of the straight across the seam are one piece.
    assert_eq!(lap[2].start, 350);
    assert_eq!(lap[2].length_m, 50.0);
}

#[test]
fn balance_turns_makes_a_whole_turn_without_flipping_a_corner() {
    let mut pieces = [
        piece(0, 50.0, 0.0),
        piece(50, 60.0, 3.0),
        piece(110, 60.0, 3.5),
        piece(170, 20.0, -0.1),
    ];
    balance_turns(&mut pieces);
    let total: f64 = pieces.iter().map(|p| p.turn_rad).sum();
    assert!((total - TAU).abs() < 1e-12);
    assert!(pieces[3].turn_rad < 0.0 && pieces[0].is_straight());
    // Headings follow the turns.
    assert!((pieces[2].heading_rad - pieces[1].turn_rad).abs() < 1e-12);
    // Nothing to do without corners.
    let mut straights = [piece(0, 5.0, 0.0)];
    balance_turns(&mut straights);
    assert_eq!(straights[0], piece(0, 5.0, 0.0));
}

#[test]
fn length_changes_are_the_smallest_that_close_the_gap() {
    let changes =
        length_changes(&[(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)], (4.0, 3.0)).expect("spread");
    assert_eq!(changes, vec![2.0, 3.0, -2.0]);
    // Parallel straights cannot close a sideways gap.
    assert!(length_changes(&[(1.0, 0.0), (-1.0, 0.0)], (0.0, 1.0)).is_none());
}

#[test]
fn close_gap_shuts_a_slightly_open_lap() {
    // A rounded rectangle whose far side is 3 m short and whose left side is 1 m long.
    let mut track = TrackSpec {
        elements: vec![
            straight(100.0),
            quarter(),
            straight(61.0),
            quarter(),
            straight(97.0),
            quarter(),
            straight(60.0),
            quarter(),
        ],
        start: Some(Pose::default()),
        rotation_rad: None,
        closed: true,
    };
    assert!(!build_layout(&track).expect("builds").closed);
    close_gap(&mut track).expect("builds");
    assert!(build_layout(&track).expect("builds").closed);
}

#[test]
fn close_gap_leaves_a_lap_its_straights_cannot_close() {
    // Two parallel straights cannot close a sideways gap; the lap is left as it was.
    let mut track = TrackSpec {
        elements: vec![
            straight(100.0),
            quarter(),
            quarter(),
            straight(100.0),
            quarter(),
        ],
        start: Some(Pose::default()),
        rotation_rad: None,
        closed: true,
    };
    let before = track.clone();
    close_gap(&mut track).expect("builds");
    assert_eq!(track, before);
}
