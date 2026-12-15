//! Unit tests for the parent module.
use super::*;

/// A square ring from (`lo`, `lo`) to (`hi`, `hi`).
fn square(lo: f64, hi: f64) -> Vec<PlanPoint> {
    vec![(lo, lo), (hi, lo), (hi, hi), (lo, hi)]
}

#[test]
fn a_single_ring_holds_its_inside_only() {
    let index = HoleIndex::new(&[vec![square(0.0, 10.0)]], 4.0);
    assert!(index.contains((5.0, 5.0)));
    assert!(index.contains((0.5, 9.5)));
    assert!(!index.contains((-1.0, 5.0)));
    assert!(!index.contains((11.0, 5.0)));
    assert!(!index.contains((5.0, 20.0)));
}

#[test]
fn two_rings_in_one_hole_follow_the_even_odd_rule() {
    // A road between an outer and an inner loop: the infield is not the road.
    let index = HoleIndex::new(&[vec![square(0.0, 30.0), square(10.0, 20.0)]], 4.0);
    assert!(index.contains((5.0, 15.0)));
    assert!(!index.contains((15.0, 15.0)));
    assert!(!index.contains((40.0, 15.0)));
}

#[test]
fn separate_holes_each_count() {
    // Overlapping holes are not cancelled out: inside either is inside.
    let index = HoleIndex::new(&[vec![square(0.0, 10.0)], vec![square(5.0, 15.0)]], 4.0);
    assert!(index.contains((7.0, 7.0)));
    assert!(index.contains((2.0, 2.0)));
    assert!(index.contains((13.0, 13.0)));
    assert!(!index.contains((2.0, 13.0)));
    // No holes: nothing is inside.
    assert!(!HoleIndex::new(&[], 4.0).contains((0.0, 0.0)));
}

#[test]
fn tall_edges_join_every_strip_they_cross() {
    // A ring far taller than a strip still tests right in each strip.
    let index = HoleIndex::new(
        &[vec![vec![
            (0.0, -100.0),
            (2.0, -100.0),
            (2.0, 100.0),
            (0.0, 100.0),
        ]]],
        1.0,
    );
    for y in [-99.5, -50.0, 0.25, 73.0, 99.5] {
        assert!(index.contains((1.0, y)), "{y}");
        assert!(!index.contains((3.0, y)), "{y}");
    }
    assert_eq!(strip_of(-0.5, 1.0), -1);
    assert_eq!(strip_of(2.5, 1.0), 2);
}
