//! Unit tests for the parent module.
use super::cells::cell_of;
use super::*;
use crate::math::Vec3;
use crate::surface::CrossProfile;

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

/// An open road: along X at 0 m from x = -80 to 80, a long detour, then back along Z
/// over the first stretch at `deck_m`, from z = 80 to -80. Samples every 2 m on the
/// straights; returns the road and the index of the first deck sample.
fn crossing(deck_m: f64) -> (Vec<RoadSample>, usize) {
    let mut road: Vec<RoadSample> = (-40..=40)
        .map(|i| sample(f64::from(i) * 2.0, 0.0, 0.0))
        .collect();
    road.push(sample(300.0, deck_m, 300.0));
    let first_deck = road.len();
    road.extend((-40..=40).map(|i| sample(0.0, deck_m, -f64::from(i) * 2.0)));
    (road, first_deck)
}

/// The deck sample of [`crossing`] at plan `z`.
fn deck_at(first_deck: usize, z: f64) -> usize {
    first_deck + (40.0 - z / 2.0) as usize
}

#[test]
fn a_deck_stands_clear_over_the_road_below_and_its_approach_does_not() {
    // 8 m up: clear within 5 + 5 + 2 + 8 / 0.6 = 25.3 m of the lower road's centre.
    let (road, first) = crossing(8.0);
    let found = Overpasses::find(&road);
    assert!(found.any());
    assert!(found.is_clear(deck_at(first, 0.0)) && found.is_clear(deck_at(first, -24.0)));
    assert!(!found.is_clear(deck_at(first, 28.0)) && !found.is_clear(deck_at(first, -60.0)));
    // The lower road is never a deck.
    assert!((0..first).all(|i| !found.is_clear(i)));
}

#[test]
fn a_crossing_too_low_for_a_bridge_has_no_deck() {
    let (road, _) = crossing(OVERPASS_CLEARANCE_M - 0.5);
    assert!(!Overpasses::find(&road).any());
}

#[test]
fn a_raised_leg_beside_a_lower_one_is_not_a_bridge() {
    // A hairpin: back along z = 16 at 6 m beside the leg at 0 m, never over it.
    let mut road: Vec<RoadSample> = (-40..=40)
        .map(|i| sample(f64::from(i) * 2.0, 0.0, 0.0))
        .collect();
    road.push(sample(300.0, 6.0, -300.0));
    road.extend((-40..=40).map(|i| sample(-f64::from(i) * 2.0, 6.0, 16.0)));
    assert!(!Overpasses::find(&road).any());
}

#[test]
fn a_deck_ends_past_its_crossing_even_beside_the_road() {
    // The deck crosses the lower road (along X at 0 m), turns and runs 200 m beside it,
    // 20 m away and 8 m up: only the stretch near the crossing is a deck.
    let mut road: Vec<RoadSample> = (-150..=150)
        .map(|i| sample(f64::from(i) * 2.0, 0.0, 0.0))
        .collect();
    road.push(sample(300.0, 8.0, -300.0));
    let first = road.len();
    road.extend((-20..=10).map(|i| sample(0.0, 8.0, -f64::from(i) * 2.0)));
    road.extend((1..=100).map(|i| sample(f64::from(i) * 2.0, 8.0, -20.0)));
    let found = Overpasses::find(&road);
    assert!(found.is_clear(first + 20));
    let leg = first + 31;
    assert!(!found.is_clear(leg + 60) && !found.is_clear(leg + 99));
}

#[test]
fn a_steep_road_is_not_a_bridge_over_itself() {
    // A 40% climb: each sample is 4 m over the one 10 m back, but on the same stretch.
    let road: Vec<RoadSample> = (0..60)
        .map(|i| sample(f64::from(i) * 2.0, f64::from(i) * 0.8, 0.0))
        .collect();
    assert!(!Overpasses::find(&road).any());
    assert_eq!(Overpasses::find(&[]), Overpasses::default());
}

#[test]
fn a_closed_loop_counts_its_repeated_sample_once() {
    // The crossing, closed back to its first sample: same decks, indices wrap.
    let (mut road, first) = crossing(8.0);
    road.push(road[0]);
    let found = Overpasses::find(&road);
    assert!(found.closed && found.clear.len() == road.len() - 1);
    assert!(found.is_clear(deck_at(first, 0.0)));
    assert_eq!(found.is_clear(road.len() - 1), found.is_clear(0));
}

#[test]
fn segments_onto_a_deck_count_as_bridge() {
    let found = Overpasses {
        clear: vec![false, false, true, true, false, false],
        closed: true,
        ..Overpasses::default()
    };
    let bridge: Vec<bool> = (0..6).map(|k| found.segment_clear(k)).collect();
    assert_eq!(bridge, [false, true, true, true, false, false]);
    // The closing segment (5 to 0) wraps; an open road clamps to its last sample.
    let open = Overpasses {
        clear: vec![false, true],
        closed: false,
        ..Overpasses::default()
    };
    assert!(open.is_clear(7) && !Overpasses::default().is_clear(0));
}

#[test]
fn runs_split_the_road_into_ground_and_decks() {
    // A loop whose deck wraps past the start: the first ground run starts after it.
    let found = Overpasses {
        clear: vec![true, false, false, true, true, false, true],
        closed: true,
        ..Overpasses::default()
    };
    assert_eq!(found.runs(false), [(1, 2), (5, 1)]);
    assert_eq!(found.runs(true), [(3, 2), (6, 2)]);
    // An open road starts at its first sample; a loop with no decks is one run.
    let open = Overpasses {
        clear: vec![true, false, false],
        closed: false,
        ..Overpasses::default()
    };
    assert_eq!(
        (open.runs(true), open.runs(false)),
        (vec![(0, 1)], vec![(1, 2)])
    );
    let level = Overpasses {
        clear: vec![false; 4],
        closed: true,
        ..Overpasses::default()
    };
    assert_eq!(level.runs(false), [(0, 4)]);
}

#[test]
fn distances_add_up_in_plan() {
    let road = [
        sample(0.0, 0.0, 0.0),
        sample(3.0, 9.0, 4.0),
        sample(3.0, 0.0, 10.0),
    ];
    assert_eq!(distances_along(&road), [0.0, 5.0, 11.0]);
}

#[test]
fn closest_clamps_to_the_segment() {
    let (a, b) = (sample(0.0, 0.0, 0.0), sample(10.0, 0.0, 0.0));
    assert_eq!(closest(&sample(4.0, 0.0, 3.0), &a, &b), (0.4, 3.0));
    assert_eq!(closest(&sample(-3.0, 0.0, 4.0), &a, &b), (0.0, 5.0));
    assert_eq!(closest(&sample(1.0, 0.0, 0.0), &a, &a).0, 0.0);
}

#[test]
fn passes_under_needs_height_nearness_and_distance_along() {
    let (road, first) = crossing(8.0);
    let along = distances_along(&road);
    let over = deck_at(first, 0.0);
    // The lower road's segment at x = 0 passes under; the deck's own neighbour does not.
    assert_eq!(
        passes_under(&road, &along, f64::INFINITY, over, 40).map(|p| p.over),
        Some(true)
    );
    assert_eq!(
        passes_under(&road, &along, f64::INFINITY, over, over - 1),
        None
    );
    // 20 m out along the deck it is near the lower road but not over it.
    let beside = deck_at(first, 20.0);
    assert_eq!(
        passes_under(&road, &along, f64::INFINITY, beside, 40).map(|p| p.over),
        Some(false)
    );
    // The reach: both half-widths, the shoulder and an 8 m fall at a 0.6 grade.
    let reach = passes_under(&road, &along, f64::INFINITY, over, 40)
        .unwrap()
        .reach_m;
    assert!((reach - (10.0 + 2.0 + 8.0 / 0.6)).abs() < 1e-9);
    // Far out along the lower road it is too far away in plan.
    assert_eq!(passes_under(&road, &along, f64::INFINITY, over, 0), None);
}

#[test]
fn cells_list_the_segments_near_a_sample() {
    let (road, first) = crossing(8.0);
    let cells = Cells::new(&road);
    let near: Vec<usize> = cells.near(&road[deck_at(first, 0.0)]).collect();
    assert!(near.contains(&40));
    assert_eq!(cell_of(-1.0, 33.0), (-1, 1));
}

#[test]
fn segments_apart_is_zero_where_they_cross() {
    let (p, q) = (sample(-5.0, 0.0, 0.0), sample(5.0, 0.0, 0.0));
    assert_eq!(
        segments_apart(&p, &q, &sample(0.0, 0.0, -5.0), &sample(0.0, 0.0, 5.0)),
        0.0
    );
    assert_eq!(
        segments_apart(&p, &q, &sample(8.0, 0.0, -5.0), &sample(8.0, 0.0, 5.0)),
        3.0
    );
}

#[test]
fn a_deck_knows_its_height_over_the_road_below_and_the_gap_to_it() {
    // 8 m up over a 10 m road: over the crossing the footprints overlap (negative gap),
    // 20 m along the deck its edge is 20 - 5 - 5 = 10 m from the lower road's.
    let (road, first) = crossing(8.0);
    let found = Overpasses::find(&road);
    let at = deck_at(first, 0.0);
    assert!((found.under_m(at) - 8.0).abs() < 1e-9 && found.gap_m(at) < 0.0);
    assert!((found.gap_m(deck_at(first, 20.0)) - 10.0).abs() < 1e-9);
    // The lower road, a level road and an empty one pass nothing.
    assert!(found.under_m(0).abs() < 1e-9 && found.gap_m(0).abs() < 1e-9);
    assert!(Overpasses::default().under_m(3).abs() < 1e-9);
    // A closed loop wraps its repeated sample.
    let mut closed = road.clone();
    closed.push(closed[0]);
    let loop_found = Overpasses::find(&closed);
    assert!((loop_found.under_m(at + closed.len() - 1) - 8.0).abs() < 1e-9);
}
