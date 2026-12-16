//! Unit tests for the heights of a pit lane crossing the track.

use super::*;
use crate::pit::{MAX_RAMP_GRADE, PitEnd};

/// Samples every metre for `n` metres.
fn along(n: usize) -> Vec<f64> {
    (0..n).map(|i| i as f64).collect()
}

/// A crossing over samples `first` to `last`, held at grade up to `before` and from `after`.
fn crossing(first: usize, last: usize, before: usize, after: usize) -> Crossing {
    Crossing {
        end: PitEnd::Exit,
        first,
        last,
        clearance_m: 5.0,
        grade_before: before,
        grade_after: after,
    }
}

/// The steepest grade between neighbouring samples, one metre apart.
fn steepest(heights: &[f64]) -> f64 {
    heights
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f64::max)
}

#[test]
fn the_deck_stands_its_clearance_over_the_highest_road_under_it() {
    // A road on level ground, its crown 0.2 m up somewhere under the deck.
    let ground = vec![0.0; 400];
    let mut top = ground.clone();
    top[200] = 0.2;
    let heights = crossing_heights(&along(400), &ground, &top, &[crossing(190, 210, 10, 390)]);
    assert!(heights[190..=210].iter().all(|h| (h - 5.2).abs() < 1e-12));
    // Eased ramps either side at no more than the steepest grade, down to the ground.
    assert!(steepest(&heights) <= MAX_RAMP_GRADE + 1e-9);
    let length = ramp_length_m(5.2).ceil() as usize;
    assert!(heights[190 - length - 1] == 0.0 && heights[210 + length + 1] == 0.0);
    assert!(heights[150] > 0.0 && heights[250] > 0.0);
    // The ends held at grade are untouched.
    assert!(
        heights[..=10]
            .iter()
            .chain(&heights[390..])
            .all(|&h| h == 0.0)
    );
}

#[test]
fn a_ramp_short_of_room_is_steeper_but_keeps_the_ends_at_grade() {
    let ground = vec![1.0; 100];
    let heights = crossing_heights(&along(100), &ground, &ground, &[crossing(40, 60, 20, 80)]);
    assert!((heights[40] - 6.0).abs() < 1e-12);
    assert_eq!((heights[20], heights[80]), (1.0, 1.0));
    assert!(steepest(&heights) > MAX_RAMP_GRADE);
    assert!(heights[21] > 1.0 && heights[79] > 1.0);
}

#[test]
fn rising_ground_wins_over_a_ramp() {
    // Ground climbing past the deck's height beyond the crossing's end.
    let ground: Vec<f64> = (0..300).map(|i| if i > 250 { 10.0 } else { 0.0 }).collect();
    let heights = crossing_heights(&along(300), &ground, &ground, &[crossing(100, 120, 5, 295)]);
    assert!(heights[260..].iter().all(|&h| h == 10.0));
}

#[test]
fn a_crossing_held_at_grade_is_left_on_the_ground() {
    let ground = vec![0.0; 50];
    let heights = crossing_heights(&along(50), &ground, &ground, &[crossing(10, 20, 30, 40)]);
    assert_eq!(heights, ground);
}

#[test]
fn a_ramp_with_no_room_changes_nothing() {
    let (a, ground) = (along(10), vec![0.0; 10]);
    let mut heights = ground.clone();
    let lane = Lane {
        along: &a,
        ground: &ground,
    };
    lane.ramp(&mut heights, 5.0, 4, 4);
    assert_eq!(heights, ground);
}
