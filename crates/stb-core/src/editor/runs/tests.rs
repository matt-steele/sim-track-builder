//! Unit tests for runs of straights and kinks (T-156).

use super::*;
use crate::editor::{DEFAULT_WIDTH_M, ElementKind, new_element};

/// A straight.
fn s() -> ElementSpec {
    new_element(ElementKind::Straight, DEFAULT_WIDTH_M)
}

/// A corner turning `deg` degrees.
fn c(deg: f64) -> ElementSpec {
    let mut corner = new_element(ElementKind::Corner, DEFAULT_WIDTH_M);
    if let ElementSpec::Corner(spec) = &mut corner {
        spec.turn_deg = deg;
    }
    corner
}

/// A run of `count` elements from `first`, of `total`.
fn run(first: usize, count: usize, total: usize) -> Run {
    Run {
        first,
        count,
        total,
    }
}

#[test]
fn a_single_run_holds_one_element() {
    let one = Run::single(3, 5);
    assert_eq!(one.indices().collect::<Vec<_>>(), vec![3]);
    assert_eq!(one.last(), 3);
    assert!(one.contains(3) && !one.contains(2) && !one.contains(9));
}

#[test]
fn indices_and_last_wrap_past_the_end() {
    let wrapped = run(4, 3, 5);
    assert_eq!(wrapped.indices().collect::<Vec<_>>(), vec![4, 0, 1]);
    assert_eq!(wrapped.last(), 1);
}

#[test]
fn contains_counts_round_the_lap() {
    let wrapped = run(4, 3, 5);
    assert!(wrapped.contains(4) && wrapped.contains(0) && wrapped.contains(1));
    assert!(!wrapped.contains(2) && !wrapped.contains(3) && !wrapped.contains(5));
}

#[test]
fn kink_deg_takes_gentle_corners_only() {
    assert_eq!(kink_deg(&s()), None);
    assert_eq!(kink_deg(&c(8.0)), Some(8.0));
    assert_eq!(kink_deg(&c(KINK_MAX_DEG)), Some(KINK_MAX_DEG));
    assert_eq!(kink_deg(&c(KINK_MAX_DEG + 0.1)), None);
    assert_eq!(kink_deg(&c(f64::NAN)), None);
}

#[test]
fn is_straight_tells_straights_from_corners() {
    assert!(is_straight(&s()));
    assert!(!is_straight(&c(5.0)));
}

#[test]
fn runs_join_straights_across_kinks_and_stop_at_sharp_corners() {
    // Straight, kink, straight, sharp corner, straight, kink (trailing), sharp corner.
    let elements = [s(), c(8.0), s(), c(90.0), s(), c(5.0), c(90.0)];
    assert_eq!(runs(&elements, false), vec![run(0, 3, 7), run(4, 1, 7)]);
}

#[test]
fn runs_wrap_past_the_lap_origin_on_a_circuit() {
    // The last straight and kink continue onto the first straight on a circuit only.
    let elements = [s(), c(90.0), s(), c(90.0), s(), c(6.0)];
    assert_eq!(runs(&elements, true), vec![run(2, 1, 6), run(4, 3, 6)]);
    assert_eq!(
        runs(&elements, false),
        vec![run(0, 1, 6), run(2, 1, 6), run(4, 1, 6)]
    );
}

#[test]
fn a_loop_of_only_straights_and_kinks_opens_after_its_sharpest_kink() {
    // A real polygon circuit: 36 straights and 36 kinks, all of 10 degrees but the first
    // (9). The loop bends too much to be one run, so it opens after the first 10 degree
    // kink (element 3), not at the lap origin.
    let mut elements: Vec<ElementSpec> = (0..36).flat_map(|_| [s(), c(KINK_MAX_DEG)]).collect();
    elements[1] = c(9.0);
    assert_eq!(sharpest_kink(&elements), Some(3));
    let found = runs(&elements, true);
    // Every element sits in at most one run, and the lap origin does not split one: the
    // run holding element 0 also holds the elements before it.
    let first = found
        .iter()
        .find(|r| r.contains(0))
        .expect("element 0 is in a run");
    assert!(first.contains(70), "{first:?}");
    let total: usize = found.iter().map(|r| r.count).sum();
    assert!(total < elements.len());
}

#[test]
fn sharpest_kink_is_the_first_of_the_sharpest() {
    assert_eq!(
        sharpest_kink(&[s(), c(5.0), c(8.0), c(8.0), c(90.0)]),
        Some(2)
    );
    assert_eq!(sharpest_kink(&[s(), c(90.0)]), None);
}

#[test]
fn split_cuts_a_run_that_bends_too_much_at_its_sharpest_kink() {
    // 8 + 10 + 8 = 26 degrees is over the limit: cut at the 10 degree kink.
    let elements = [s(), c(8.0), s(), c(10.0), s(), c(8.0), s()];
    let mut out = Vec::new();
    split(&elements, run(0, 7, 7), &mut out);
    assert_eq!(out, vec![run(0, 3, 7), run(4, 3, 7)]);
    // Within the limit it stays whole.
    let gentle = [s(), c(8.0), s(), c(10.0), s()];
    let mut out = Vec::new();
    split(&gentle, run(0, 5, 5), &mut out);
    assert_eq!(out, vec![run(0, 5, 5)]);
}

#[test]
fn split_drops_a_side_with_no_straight() {
    // Three kinks of 9 degrees between two straights: cut at the first, then again.
    let elements = [s(), c(9.0), c(9.0), c(9.0), s()];
    let mut out = Vec::new();
    split(&elements, run(0, 5, 5), &mut out);
    assert_eq!(out, vec![run(0, 1, 5), run(4, 1, 5)]);
}

#[test]
fn run_holding_finds_the_run_or_the_element_alone() {
    let elements = [s(), c(8.0), s(), c(90.0)];
    assert_eq!(run_holding(&elements, false, 1), run(0, 3, 4));
    assert_eq!(run_holding(&elements, false, 3), Run::single(3, 4));
}

#[test]
fn plain_run_takes_neighbouring_straights_only() {
    let elements = [s(), s(), c(5.0), s(), s()];
    assert_eq!(plain_run(&elements, 1), 0..=1);
    assert_eq!(plain_run(&elements, 3), 3..=4);
}
