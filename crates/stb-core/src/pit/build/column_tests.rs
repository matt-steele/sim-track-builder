//! Unit tests for boxes laid out in several columns (T-281).
use super::*;
use crate::pit::test_support::{STRAIGHT_M, ids, stadium};

/// A straight lane with `count` boxes in `columns` columns on `side`, and its placed boxes.
fn placed(columns: usize, count: usize, side: Side) -> (PitLaneSpec, PitShape, Vec<PitBox>) {
    let mut spec = PitLaneSpec::beside("e1", STRAIGHT_M, side);
    spec.boxes.count = count;
    spec.boxes.columns = columns;
    spec.boxes.spacing_m = 12.0;
    let shape = crate::pit::build_pit(&spec, &ids(), &stadium()).unwrap();
    let boxes = place_boxes(&spec, &shape);
    (spec, shape, boxes)
}

/// How far box `b` sits left of the lane's centre line (the lane's left is positive).
fn left_of_centre(shape: &PitShape, b: &PitBox) -> f64 {
    let at = shape.sample_at(b.s);
    let (dx, dy) = (b.pose.x - at.pose.x, b.pose.y - at.pose.y);
    -dx * at.pose.heading.sin() + dy * at.pose.heading.cos()
}

#[test]
fn two_columns_share_a_row_and_p1_is_the_row_nearest_the_exit() {
    let (_, shape, boxes) = placed(2, 6, Side::Left);
    assert_eq!(boxes.len(), 6);
    // P1 and P2 share the last row along the body; each pair after is one row spacing back.
    assert!((boxes[0].s - boxes[1].s).abs() < 1e-9);
    assert!((boxes[0].s - boxes[2].s - 12.0).abs() < 1e-9);
    assert!(boxes[0].s > boxes[4].s);
    // Every box is exactly halfway between the lane's centre and its side's edge.
    for b in &boxes {
        let half = shape.sample_at(b.s).half_width;
        assert!((left_of_centre(&shape, b).abs() - half / 2.0).abs() < 1e-6);
    }
}

#[test]
fn p1_sits_on_the_side_setting_and_p2_across_from_it() {
    for (side, sign) in [(Side::Left, 1.0), (Side::Right, -1.0)] {
        let (_, shape, boxes) = placed(2, 4, side);
        assert!(left_of_centre(&shape, &boxes[0]) * sign > 0.0);
        assert!(left_of_centre(&shape, &boxes[1]) * sign < 0.0);
        assert!(left_of_centre(&shape, &boxes[2]) * sign > 0.0);
    }
}

#[test]
fn an_odd_count_leaves_the_last_row_with_one_box() {
    let (_, shape, boxes) = placed(2, 5, Side::Left);
    assert_eq!(boxes.len(), 5);
    // P5 is alone in the row furthest from the exit, in the P1 column.
    assert!(boxes[4].s < boxes[2].s && boxes[4].s < boxes[3].s);
    assert!(left_of_centre(&shape, &boxes[4]) > 0.0);
}

#[test]
fn two_columns_hold_two_boxes_per_row_that_fits() {
    let (spec, shape, one) = placed(1, 40, Side::Left);
    let rows = one.len();
    let mut two_spec = spec.clone();
    two_spec.boxes.columns = 2;
    assert_eq!(place_boxes(&two_spec, &shape).len(), (rows * 2).min(40));
}

#[test]
fn a_column_count_past_the_most_is_laid_out_as_the_most() {
    let (_, _, boxes) = placed(9, 4, Side::Left);
    let (_, _, two) = placed(crate::pit::ACTIVE_COLUMNS, 4, Side::Left);
    assert_eq!(boxes, two);
}
