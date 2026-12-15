//! Unit tests for closing paths.

use super::*;
use std::f64::consts::{FRAC_PI_2, PI};

/// Position tolerance for solved paths, metres.
const REACH_M: f64 = 1e-6;
/// Heading tolerance for solved paths, radians.
const REACH_RAD: f64 = 1e-9;

/// The medium, 10 m wide closing style.
fn style() -> CornerStyle {
    CornerStyle {
        tightness: 0.5,
        width_m: 10.0,
    }
}

/// A target pose.
fn pose(x: f64, y: f64, heading: f64) -> Pose {
    Pose { x, y, heading }
}

/// Where `elements` end when laid one after another from the origin heading east.
fn end_of(elements: &[ElementSpec]) -> Pose {
    elements
        .iter()
        .fold(Pose::default(), |at, e| build_table(e, at).end())
}

/// Whether `path` ends at `target` within the solve tolerances.
fn reaches(path: &ClosingPath, target: Pose) -> bool {
    let end = end_of(&path.elements);
    let turn = end.heading - target.heading;
    (end.x - target.x).hypot(end.y - target.y) < REACH_M
        && turn.sin().atan2(turn.cos()).abs() < REACH_RAD
}

#[test]
fn relative_pose_puts_the_target_in_the_starting_frame() {
    // Facing north from (1, 1), a point at (1, 4) heading west is 3 m ahead, turned left 90°.
    let r = relative_pose(pose(1.0, 1.0, FRAC_PI_2), pose(1.0, 4.0, PI));
    assert!((r.x - 3.0).abs() < 1e-12 && r.y.abs() < 1e-12);
    assert!((r.heading - FRAC_PI_2).abs() < 1e-12);
    // Heading changes wrap into -π..π.
    let wrapped = relative_pose(pose(0.0, 0.0, 0.0), pose(0.0, 0.0, 3.0 * FRAC_PI_2));
    assert!((wrapped.heading + FRAC_PI_2).abs() < 1e-12);
}

#[test]
fn sign_is_positive_for_left_turns() {
    assert!((sign(TurnDirection::Left) - 1.0).abs() < f64::EPSILON);
    assert!((sign(TurnDirection::Right) + 1.0).abs() < f64::EPSILON);
}

#[test]
fn styles_build_plain_corners_and_straights() {
    let ElementSpec::Corner(c) = style().corner(TurnDirection::Left, FRAC_PI_2) else {
        panic!("not a corner");
    };
    assert!((c.turn_deg - 90.0).abs() < 1e-9 && c.width_m.eq(&10.0));
    assert!(c.radius_change.eq(&0.0) && c.width_change.eq(&0.0) && c.tightness.eq(&0.5));
    let ElementSpec::Straight(s) = style().straight(42.0) else {
        panic!("not a straight");
    };
    assert_eq!(s.length_m, Some(42.0));
}

#[test]
fn element_move_measures_from_the_origin() {
    let moved = element_move(&style().straight(25.0));
    assert!((moved.x - 25.0).abs() < 1e-9 && moved.y.abs() < 1e-9 && moved.heading.eq(&0.0));
    let left = element_move(&style().corner(TurnDirection::Left, FRAC_PI_2));
    assert!(left.y > 0.0 && (left.heading - FRAC_PI_2).abs() < 1e-12);
}

#[test]
fn turns_must_lie_between_the_minimum_and_the_corner_limit() {
    assert!(turn_ok(FRAC_PI_2) && turn_ok(MAX_TURN_DEG.to_radians()));
    assert!(!turn_ok(0.0) && !turn_ok(1.5 * PI + 0.1) && !turn_ok(-0.5));
}

#[test]
fn second_turn_completes_the_heading_change() {
    let left_left = Pair {
        first: TurnDirection::Left,
        second: TurnDirection::Left,
    };
    // Turning 180° in all: 60° then 120°.
    assert!((left_left.second_turn(PI, PI / 3.0) - 2.0 * PI / 3.0).abs() < 1e-12);
    let left_right = Pair {
        first: TurnDirection::Left,
        second: TurnDirection::Right,
    };
    // No net turn: left 30° then right 30°.
    assert!((left_right.second_turn(0.0, PI / 6.0) - PI / 6.0).abs() < 1e-12);
}

#[test]
fn fit_refuses_a_second_turn_no_corner_can_make() {
    let pair = Pair {
        first: TurnDirection::Left,
        second: TurnDirection::Left,
    };
    // No net turn after 10° left would need 350° more.
    assert!(
        pair.fit(pose(100.0, 0.0, 0.0), style(), 10_f64.to_radians())
            .is_none()
    );
    assert!(pair.fit(pose(100.0, 0.0, PI), style(), FRAC_PI_2).is_some());
}

#[test]
fn bisect_finds_where_the_miss_changes_sign() {
    let pair = Pair {
        first: TurnDirection::Left,
        second: TurnDirection::Left,
    };
    let target = pose(0.0, 150.0, PI);
    let (lo, hi) = (FRAC_PI_2 - 0.4, FRAC_PI_2 + 0.4);
    let at = |t: f64| pair.fit(target, style(), t).unwrap();
    assert!((at(lo).miss_m < 0.0) != (at(hi).miss_m < 0.0), "bracket");
    let (_, fit) = pair.bisect(target, style(), (lo, at(lo)), hi);
    assert!(fit.miss_m.abs() < 1e-9);
}

#[test]
fn bisect_stops_if_the_second_turn_leaves_its_range() {
    let pair = Pair {
        first: TurnDirection::Left,
        second: TurnDirection::Left,
    };
    let target = pose(0.0, 150.0, PI);
    let lo = (FRAC_PI_2, pair.fit(target, style(), FRAC_PI_2).unwrap());
    // A bracket end past every valid turn: the first midpoint is refused, so `lo` comes back.
    let (turn, _) = pair.bisect(target, style(), lo, 4.0 * PI);
    assert!(turn.eq(&FRAC_PI_2));
}

#[test]
fn a_u_turn_back_alongside_is_two_lefts_and_a_straight() {
    // 150 m to the left, facing back: the classic return leg of an open hairpin.
    let target = pose(0.0, 150.0, PI);
    let pair = Pair {
        first: TurnDirection::Left,
        second: TurnDirection::Left,
    };
    let paths = pair.paths(target, style());
    assert!(!paths.is_empty());
    assert!(paths.iter().all(|p| reaches(p, target)));
}

#[test]
fn path_refuses_a_backwards_straight() {
    let pair = Pair {
        first: TurnDirection::Left,
        second: TurnDirection::Right,
    };
    let fit = Fit {
        miss_m: 0.0,
        length_m: -3.0,
        second_rad: 0.5,
    };
    assert!(pair.path(style(), 0.5, fit).is_none());
    let ok = pair
        .path(
            style(),
            0.5,
            Fit {
                length_m: 20.0,
                ..fit
            },
        )
        .unwrap();
    assert_eq!(ok.elements.len(), 3);
}

#[test]
fn stub_straights_are_dropped() {
    let kept = without_stub(vec![style().straight(0.4), style().straight(5.0)]);
    assert_eq!(kept, vec![style().straight(5.0)]);
}

#[test]
fn a_path_measures_its_elements() {
    let path = ClosingPath::of(vec![style().straight(12.0), style().straight(8.0)]);
    assert!((path.length_m - 20.0).abs() < 1e-12);
}

#[test]
fn short_paths_cover_a_target_straight_ahead_or_one_corner_away() {
    // Straight ahead: a single straight reaches it.
    let ahead = pose(80.0, 0.0, 0.0);
    assert!(
        short_paths(ahead, style())
            .iter()
            .any(|p| reaches(p, ahead))
    );
    // Where a 90° left corner then 30 m of straight ends.
    let elements = [
        style().corner(TurnDirection::Left, FRAC_PI_2),
        style().straight(30.0),
    ];
    let target = end_of(&elements);
    assert!(
        short_paths(target, style())
            .iter()
            .any(|p| reaches(p, target))
    );
    // Where 30 m of straight then a 90° right corner ends.
    let elements = [
        style().straight(30.0),
        style().corner(TurnDirection::Right, FRAC_PI_2),
    ];
    let target = end_of(&elements);
    assert!(
        short_paths(target, style())
            .iter()
            .any(|p| reaches(p, target))
    );
    // A target behind gives no backwards straight.
    assert!(
        short_paths(pose(-50.0, 0.0, 0.0), style())
            .iter()
            .all(|p| p.elements.is_empty())
    );
}

#[test]
fn closing_paths_reach_awkward_targets_shortest_first() {
    let style = style();
    for target in [
        pose(0.0, 150.0, PI),
        pose(-200.0, -40.0, 0.3),
        pose(60.0, -300.0, -2.5),
    ] {
        let paths = closing_paths(target, style);
        // Some three-element path reaches it exactly.
        assert!(
            paths
                .iter()
                .any(|p| p.elements.len() == 3 && reaches(p, target)),
            "{target:?}"
        );
        assert!(paths.windows(2).all(|w| w[0].length_m <= w[1].length_m));
        assert!(paths.iter().all(|p| !p.elements.is_empty()));
    }
}

#[test]
fn a_short_sidestep_needs_tighter_corners() {
    // 5 m across in 20 m: medium corners overshoot, hairpins fit.
    let target = pose(20.0, 5.0, 0.0);
    let exact = |s: CornerStyle| {
        closing_paths(target, s)
            .iter()
            .any(|p| p.elements.len() == 3 && reaches(p, target))
    };
    assert!(!exact(style()));
    assert!(exact(CornerStyle {
        tightness: 1.0,
        ..style()
    }));
}
