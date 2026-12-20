//! Tests for the box sizes and their overlap checks.

use super::*;
use crate::grid::{MIN_COLUMN_GAP_M, MIN_PIT_SPACING_M, MIN_ROW_GAP_M};

#[test]
fn the_defaults_do_not_overlap() {
    assert_eq!(GridShape::default().check_overlaps(), Ok(()));
}

#[test]
fn a_slot_longer_than_the_row_spacing_is_refused_with_a_sentence() {
    let shape = GridShape {
        slot_length_m: 7.0,
        row_gap_m: 5.0,
        stagger_m: 0.0,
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
        stagger_m: 0.0,
        ..GridShape::default()
    };
    assert_eq!(shape.check_overlaps(), Ok(()));
}

#[test]
fn the_smallest_spacings_hold_the_smallest_sizes() {
    // Pins the limits: a fitted size is never below its own minimum.
    const { assert!(MIN_SLOT_LENGTH_M <= MIN_ROW_GAP_M) };
    const { assert!(MIN_SLOT_WIDTH_M <= MIN_COLUMN_GAP_M) };
    const { assert!(MIN_BOX_LENGTH_M <= MIN_PIT_SPACING_M) };
}

#[test]
fn fitting_shrinks_only_the_sizes_that_overlap() {
    let tight = GridShape {
        row_gap_m: MIN_ROW_GAP_M,
        column_gap_m: MIN_COLUMN_GAP_M,
        pit_spacing_m: MIN_PIT_SPACING_M,
        ..GridShape::default()
    }
    .fitted_to_spacings();
    assert_eq!(tight.check(), Ok(()));
    assert_eq!(tight.box_length_m, MIN_PIT_SPACING_M);
    assert_eq!(tight.slot_width_m, MIN_COLUMN_GAP_M);
    let roomy = GridShape::default();
    assert_eq!(roomy.fitted_to_spacings(), roomy);
}

#[test]
fn a_stagger_over_half_the_row_spacing_is_refused_with_a_sentence() {
    let shape = GridShape {
        row_gap_m: 8.0,
        stagger_m: 4.5,
        ..GridShape::default()
    };
    assert_eq!(
        shape.check_overlaps().unwrap_err().to_string(),
        "The stagger (4.5 m) is larger than the half the row spacing (4 m), so the boxes would overlap."
    );
    assert_eq!(
        GridShape {
            stagger_m: 4.0,
            ..shape
        }
        .check_overlaps(),
        Ok(())
    );
}

#[test]
fn fitting_to_spacings_caps_the_stagger_at_half_the_row_spacing() {
    let shape = GridShape {
        row_gap_m: MIN_ROW_GAP_M,
        ..GridShape::default()
    };
    assert_eq!(shape.fitted_to_spacings().stagger_m, 2.5);
}
