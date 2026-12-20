//! Tests for the box sizes and their overlap checks.

use super::*;

#[test]
fn the_defaults_do_not_overlap() {
    assert_eq!(GridShape::default().check_overlaps(), Ok(()));
}

#[test]
fn a_slot_longer_than_the_row_spacing_is_refused_with_a_sentence() {
    let shape = GridShape {
        slot_length_m: 7.0,
        row_gap_m: 5.0,
        ..GridShape::default()
    };
    let text = shape.check_overlaps().unwrap_err().to_string();
    assert_eq!(
        text,
        "The slot length (7 m) is longer than the row spacing (5 m), so the boxes would overlap."
    );
}

#[test]
fn a_slot_wider_than_the_column_gap_is_refused_only_with_several_columns() {
    let mut shape = GridShape {
        slot_width_m: 3.5,
        column_gap_m: 3.0,
        ..GridShape::default()
    };
    assert!(shape.check_overlaps().is_err());
    shape.columns = 1;
    assert_eq!(shape.check_overlaps(), Ok(()));
}

#[test]
fn a_pit_box_longer_than_the_box_spacing_is_refused() {
    let shape = GridShape {
        box_length_m: 9.0,
        pit_spacing_m: 8.0,
        ..GridShape::default()
    };
    assert!(shape.check_overlaps().is_err());
}

#[test]
fn boxes_exactly_as_long_as_their_spacing_fit() {
    let shape = GridShape {
        slot_length_m: 5.0,
        row_gap_m: 5.0,
        ..GridShape::default()
    };
    assert_eq!(shape.check_overlaps(), Ok(()));
}
