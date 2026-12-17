//! Unit tests for the parent module.
use super::*;
use crate::math::Vec3;
use crate::surface::CrossProfile;

/// A tunnel needing a deck 5.5 m over the road.
const SPEC: TunnelSpec = TunnelSpec { min_depth_m: 5.5 };

/// A 10 m wide road sample at (`x`, `y`, `z`).
fn sample(x: f64, y: f64, z: f64) -> RoadSample {
    RoadSample {
        position: Vec3::new(x, y, z),
        half_width_m: 5.0,
        cross_slope: 0.0,
        profile: CrossProfile::FLAT,
        shape: None,
    }
}

/// An open road: along X at 0 m (samples 0 to 80, every 2 m), a long detour, then back
/// along Z over the first stretch at `deck_m` (the sample after the detour is 81).
fn crossing(deck_m: f64) -> Vec<RoadSample> {
    let mut road: Vec<RoadSample> = (-40..=40)
        .map(|i| sample(f64::from(i) * 2.0, 0.0, 0.0))
        .collect();
    road.push(sample(300.0, deck_m, 300.0));
    road.extend((-40..=40).map(|i| sample(0.0, deck_m, -f64::from(i) * 2.0)));
    road
}

#[test]
fn a_high_deck_covers_the_road_under_it_and_stays_a_bridge() {
    let found = Overpasses::find_with(&crossing(8.0), Some(SPEC));
    assert!(found.any() && found.any_covered());
    // From x = -12 to 12: 5 + 5 half widths and the margin; the deck is 8 m up.
    assert_eq!(found.covered_runs(), vec![(34, 13)]);
    assert_eq!(found.covered_under_m(40), Some(8.0));
    assert_eq!(found.covered_under_m(33), None);
    assert_eq!(found.covered_under_m(47), None);
    // The upper road is never covered.
    assert!((81..163).all(|i| found.covered_under_m(i).is_none()));
}

#[test]
fn a_crossing_lower_than_the_tunnel_needs_is_not_covered() {
    let found = Overpasses::find_with(&crossing(4.0), Some(SPEC));
    assert!(found.any() && !found.any_covered());
}

#[test]
fn without_a_tunnel_asked_for_nothing_is_covered() {
    let found = Overpasses::find(&crossing(8.0));
    assert!(found.any() && !found.any_covered() && found.covered_runs().is_empty());
    assert_eq!(found.covered_under_m(40), None);
}

#[test]
fn a_closed_loop_is_covered_across_its_start() {
    // The lower road starts at the loop's first sample and runs along X to x = 80 m;
    // the deck crosses it at x = 0 and the loop closes by a long way round.
    let mut road: Vec<RoadSample> = (-10..=40)
        .map(|i| sample(f64::from(i) * 2.0, 0.0, 0.0))
        .collect();
    road.push(sample(300.0, 8.0, 300.0));
    road.extend((-40..=40).map(|i| sample(0.0, 8.0, -f64::from(i) * 2.0)));
    road.push(sample(-300.0, 4.0, 300.0));
    road.push(road[0]);
    let found = Overpasses::find_with(&road, Some(SPEC));
    // x = -12 is before the first sample (x = -20 is sample 0): all 13 samples are in.
    assert_eq!(found.covered_runs().len(), 1);
    assert!(found.covered_under_m(10).is_some());
    // The repeated last sample reads as the first.
    assert_eq!(
        found.covered_under_m(road.len() - 1),
        found.covered_under_m(0)
    );
}

#[test]
fn a_tunnel_on_a_loop_that_wraps_the_start_is_one_run() {
    // The covered stretch is the first and last samples of the loop.
    let mut covered = vec![None; 10];
    for i in [8, 9, 0, 1] {
        covered[i] = Some(6.0);
    }
    let found = Overpasses {
        covered,
        closed: true,
        ..Overpasses::default()
    };
    assert_eq!(found.covered_runs(), vec![(8, 4)]);
}

#[test]
fn a_loop_covered_all_round_is_one_run() {
    let found = Overpasses {
        covered: vec![Some(6.0); 4],
        closed: true,
        ..Overpasses::default()
    };
    assert_eq!(found.covered_runs(), vec![(0, 4)]);
}

#[test]
fn stepping_along_a_road_wraps_only_on_a_loop() {
    assert_eq!(step_from(3, true, (5, false)), Some(4));
    assert_eq!(step_from(4, true, (5, false)), None);
    assert_eq!(step_from(4, true, (5, true)), Some(0));
    assert_eq!(step_from(0, false, (5, false)), None);
    assert_eq!(step_from(0, false, (5, true)), Some(4));
    assert_eq!(step_from(2, false, (5, true)), Some(1));
}

#[test]
fn flag_runs_join_across_the_start_of_a_loop_only_when_closed() {
    let flags = [true, true, false, false, true, true];
    assert_eq!(deck_runs(&flags, false), vec![vec![0, 1], vec![4, 5]]);
    assert_eq!(deck_runs(&flags, true), vec![vec![4, 5, 0, 1]]);
    assert!(deck_runs(&[false; 3], true).is_empty());
}

#[test]
fn road_under_a_deck_is_found_only_near_and_well_below_it() {
    let road = crossing(8.0);
    let deck: Vec<usize> = (81..162).collect();
    assert_eq!(under(&road, &deck, &road[40]), Some(8.0));
    // 14 m along the lower road is 4 m clear of the deck's edge: beyond the margin.
    assert_eq!(under(&road, &deck, &road[47]), None);
    // The deck itself is not under the deck.
    assert_eq!(under(&road, &deck, &road[120]), None);
}
