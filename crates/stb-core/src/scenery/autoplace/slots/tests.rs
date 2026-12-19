//! Unit tests for the parent module.
use super::super::road::tests::straight_road;
use super::*;

/// A left corner of `turn` degrees over `length` metres starting at `start`, after `approach`.
fn corner(start: f64, length: f64, turn: f64, approach: f64) -> Corner {
    Corner {
        start_s: start,
        end_s: start + length,
        turn_deg: turn,
        left: true,
        approach_m: approach,
    }
}

#[test]
fn every_steps_inclusively_and_refuses_bad_spacing() {
    assert_eq!(every(10.0, 50.0, 20.0), vec![10.0, 30.0, 50.0]);
    assert!(every(0.0, 10.0, 0.0).is_empty());
    assert!(every(10.0, 0.0, 5.0).is_empty());
}

#[test]
fn a_slow_corner_after_a_long_straight_gets_a_countdown() {
    let rules = PlacementRules::default();
    // 90 degrees over 60 m is a radius of about 38 m: a hairpin, so it adds the 50 m board.
    let hairpin = corner(500.0, 60.0, 90.0, 400.0);
    let got = board_distances(&rules.board, &hairpin, 2_000.0);
    assert_eq!(got, vec![300.0, 200.0, 100.0, 50.0]);
    // A short straight holds too few boards for a countdown.
    let short = corner(500.0, 60.0, 90.0, 120.0);
    assert!(board_distances(&rules.board, &short, 2_000.0).is_empty());
    // A fast, gentle corner gets none.
    let fast = corner(500.0, 600.0, 50.0, 400.0);
    assert!(board_distances(&rules.board, &fast, 2_000.0).is_empty());
    let slight = corner(500.0, 60.0, 20.0, 400.0);
    assert!(board_distances(&rules.board, &slight, 2_000.0).is_empty());
}

#[test]
fn boards_stand_on_the_outside_facing_oncoming_cars_with_their_distance() {
    let rules = PlacementRules::default();
    let mut road = straight_road();
    road.lap_m = 2_000.0;
    road.closed = true;
    road.corners = vec![corner(1_000.0, 60.0, 90.0, 800.0)];
    let slots = board_slots(&rules, &road);
    assert_eq!(slots.len(), 4);
    assert!(slots.iter().all(|s| s.side == Side::Right));
    assert!(slots.iter().all(|s| s.facing == Facing::Oncoming));
    assert_eq!(slots[0].text.as_deref(), Some("300"));
    assert!((slots[0].s - 700.0).abs() < 1e-9);
}

#[test]
fn a_seed_moves_the_phase_but_seed_zero_does_not() {
    let rules = PlacementRules::default();
    assert!(phase(&rules, 250.0, 0).abs() < 1e-12);
    let moved = phase(&rules, 250.0, 7);
    assert!(moved != 0.0 && moved.abs() <= rules.jitter_share * 250.0);
    assert!((phase(&rules, 250.0, 7) - moved).abs() < 1e-12);
}

#[test]
fn marshals_alternate_sides_on_a_straight_and_stand_outside_the_corner_ahead() {
    let rules = PlacementRules::default();
    let mut road = straight_road();
    road.lap_m = 1_000.0;
    road.closed = true;
    road.start_s = 0.0;
    let slots = marshal_slots(&rules, &road, 0);
    assert_eq!(slots[0].side, Side::Left);
    assert_eq!(slots[1].side, Side::Right);
    assert!((slots[0].s - 125.0).abs() < 1e-9);
    // A left corner starting 100 m after the first post pulls it to the outside (right).
    road.corners = vec![corner(225.0, 50.0, 90.0, 300.0)];
    assert_eq!(marshal_slots(&rules, &road, 0)[0].side, Side::Right);
    // With two corners ahead the nearer one decides, here a right turn after the left one.
    let mut right = corner(180.0, 40.0, 90.0, 300.0);
    right.left = false;
    road.corners = vec![corner(225.0, 50.0, 90.0, 300.0), right];
    assert_eq!(marshal_slots(&rules, &road, 0)[0].side, Side::Left);
}

#[test]
fn open_roads_run_marshals_to_the_last_station() {
    let rules = PlacementRules::default();
    let mut road = straight_road();
    assert!(marshal_slots(&rules, &road, 0).is_empty());
    // Stretched to 300 m the first post fits, at half the spacing.
    road.stations.last_mut().unwrap().s = 300.0;
    assert_eq!(marshal_slots(&rules, &road, 0).len(), 1);
}

#[test]
fn grandstands_centre_on_the_start_line_opposite_the_pits_and_stay_on_the_straight() {
    let rules = PlacementRules::default();
    let mut road = straight_road();
    road.start_s = 50.0;
    let slots = grandstand_slots(&rules, &road);
    assert_eq!(slots.len(), rules.grandstand.count);
    assert!(slots.iter().all(|s| s.side == Side::Left));
    road.main = (45.0, 55.0);
    assert!(grandstand_slots(&rules, &road).len() < rules.grandstand.count);
}

#[test]
fn poles_run_along_the_main_straight_on_the_pit_side() {
    let rules = PlacementRules::default();
    let road = straight_road();
    let slots = pole_slots(&rules, &road, 0);
    assert_eq!(slots.len(), 1);
    assert!(slots.iter().all(|s| s.side == Side::Right));
    assert!((slots[0].s - 45.0).abs() < 1e-9);
}

#[test]
fn tyre_runs_need_a_fast_corner_and_a_long_approach() {
    let rules = PlacementRules::default();
    let mut road = straight_road();
    road.corners = vec![
        corner(100.0, 80.0, 90.0, 400.0),
        corner(300.0, 80.0, 90.0, 100.0),
        corner(500.0, 80.0, 30.0, 400.0),
    ];
    let slots = tecpro_slots(&rules, &road);
    assert_eq!(slots.len(), 1);
    assert!((slots[0].s - 100.0).abs() < 1e-9);
}

#[test]
fn hoardings_run_from_the_middle_of_each_sharp_corner() {
    let rules = PlacementRules::default();
    let mut road = straight_road();
    road.lap_m = 1_000.0;
    road.closed = true;
    road.corners = vec![
        corner(100.0, 80.0, 90.0, 400.0),
        corner(500.0, 80.0, 10.0, 400.0),
    ];
    let slots = hoarding_slots(&rules, &road);
    assert_eq!(slots.len(), rules.hoarding.count);
    assert!((slots[0].s - 140.0).abs() < 1e-9);
    assert!((slots[1].s - 147.0).abs() < 1e-9);
}

#[test]
fn all_slots_list_boards_before_marshals_and_poles_last() {
    let rules = PlacementRules::default();
    let mut road = straight_road();
    road.lap_m = 2_000.0;
    road.closed = true;
    road.main = (0.0, 100.0);
    road.corners = vec![corner(1_000.0, 60.0, 90.0, 800.0)];
    let slots = all_slots(&rules, &road, 0);
    assert_eq!(slots.first().map(|s| s.rule), Some(Rule::BrakingBoard));
    assert_eq!(slots.last().map(|s| s.rule), Some(Rule::LightPole));
}
