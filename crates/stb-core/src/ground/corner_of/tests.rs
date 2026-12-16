//! Unit tests for the parent module.
use super::*;
use crate::layout::build_layout;
use crate::pit::test_support::stadium_spec;

#[test]
fn a_place_belongs_to_the_nearest_corner_in_lap_order() {
    let layout = build_layout(&stadium_spec()).unwrap();
    assert_eq!(layout.corners.len(), 2);
    let (first, second) = (&layout.corners[0], &layout.corners[1]);
    let mid = |c: &CornerFeature| f64::midpoint(c.start_s, c.end_s);
    assert_eq!(corner_number(&layout, mid(first)), Some(1));
    assert_eq!(corner_number(&layout, mid(second)), Some(2));
    // Just short of the second corner, and just past the first, on the straights.
    assert_eq!(corner_number(&layout, second.start_s - 5.0), Some(2));
    assert_eq!(corner_number(&layout, first.end_s + 5.0), Some(1));
}

#[test]
fn a_circuit_counts_the_distance_through_the_start_line() {
    let layout = build_layout(&stadium_spec()).unwrap();
    // Just before the start line is nearer the last corner the short way round.
    let near_end = layout.length_m - 1.0;
    let last = layout.corners.len();
    let back = corner_number(&layout, near_end).unwrap();
    assert!(back == last || back == 1);
    let gap = gap_to(
        &layout.corners[0],
        layout.length_m - 1.0,
        layout.length_m,
        true,
    );
    let open = gap_to(
        &layout.corners[0],
        layout.length_m - 1.0,
        layout.length_m,
        false,
    );
    assert!(gap <= open);
}

#[test]
fn a_layout_with_no_corner_has_no_number() {
    let mut layout = build_layout(&stadium_spec()).unwrap();
    layout.corners.clear();
    assert_eq!(corner_number(&layout, 10.0), None);
}
