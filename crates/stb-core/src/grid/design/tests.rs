//! Unit tests for the parent module.
use super::*;
use crate::grid::{MAX_BOX_LENGTH_M, MAX_BOX_WIDTH_M, MAX_SLOT_LENGTH_M, MAX_SLOT_WIDTH_M};

#[test]
fn the_default_design_checks_and_matches_the_old_grid() {
    // Twelve slots and boxes, two staggered columns, pole left, boxes right.
    let design = GridDesign::default();
    assert_eq!(design.check(), Ok(()));
    assert_eq!((design.slots, design.boxes), (12, 12));
    assert_eq!(design.shape.columns, 2);
    assert_eq!(design.shape.row_style, RowStyle::Staggered);
    assert_eq!(design.shape.pole_side, Side::Left);
    assert_eq!(design.shape.pit_side, Side::Right);
}

#[test]
fn counts_out_of_range_are_refused() {
    for (slots, boxes, field) in [(0, 1, "slots"), (25, 1, "slots"), (1, 0, "boxes")] {
        let design = GridDesign {
            slots,
            boxes,
            ..GridDesign::default()
        };
        let bad = if field == "slots" { slots } else { boxes };
        assert_eq!(design.check(), Err(GridError::BadCount(field, bad)));
    }
    let mut design = GridDesign::default();
    design.shape.columns = MAX_COLUMNS + 1;
    assert_eq!(design.check(), Err(GridError::BadCount("columns", 4)));
}

#[test]
fn every_distance_is_checked_against_its_limits() {
    // Each field, set past its limit (or to NaN), is the one the error names.
    type Set = fn(&mut GridShape, f64);
    let fields: [(&str, Set, f64); 6] = [
        ("rowGapM", |s, v| s.row_gap_m = v, MAX_ROW_GAP_M),
        ("columnGapM", |s, v| s.column_gap_m = v, MAX_COLUMN_GAP_M),
        ("setbackM", |s, v| s.setback_m = v, MAX_SETBACK_M),
        ("pitSpacingM", |s, v| s.pit_spacing_m = v, MAX_PIT_SPACING_M),
        ("pitOffsetM", |s, v| s.pit_offset_m = v, MAX_PIT_OFFSET_M),
        ("pitFirstM", |s, v| s.pit_first_m = v, MAX_PIT_FIRST_M),
    ];
    for (name, set, max) in fields {
        let mut shape = GridShape::default();
        set(&mut shape, max);
        assert_eq!(shape.check(), Ok(()), "{name} at its limit");
        set(&mut shape, max + 1.0);
        assert_eq!(shape.check(), Err(GridError::BadDistance(name, max + 1.0)));
        set(&mut shape, f64::NAN);
        assert!(shape.check().is_err(), "{name} NaN");
    }
}

#[test]
fn errors_read_as_one_line() {
    assert_eq!(
        GridError::BadCount("slots", 0).to_string(),
        "slots cannot be 0"
    );
    assert_eq!(
        GridError::BadDistance("rowGapM", 2.5).to_string(),
        "rowGapM cannot be 2.5 m"
    );
}

#[test]
fn saves_flat_in_camel_case_and_fills_missing_fields() {
    // The shape's fields sit beside the counts.
    let text = serde_json::to_value(GridDesign::default()).unwrap();
    assert_eq!(text["slots"], 12);
    assert_eq!(text["rowGapM"], 8.0);
    assert_eq!(text["poleSide"], "left");
    assert_eq!(text["pitSide"], "right");
    assert_eq!(text["rowStyle"], "staggered");
    // A save with only some fields reads, the rest from the defaults.
    let read: GridDesign = serde_json::from_str(r#"{"slots": 6, "columns": 3}"#).unwrap();
    assert_eq!(read.slots, 6);
    assert_eq!(read.shape.columns, 3);
    assert_eq!(read.boxes, DEFAULT_PIT_BOXES);
    assert_eq!(read.shape.row_gap_m, DEFAULT_ROW_GAP_M);
    // And a full one round-trips.
    let back: GridDesign = serde_json::from_value(text).unwrap();
    assert_eq!(back, GridDesign::default());
}

#[test]
fn the_first_pit_box_may_start_behind_the_line_but_no_further_than_its_limit() {
    // T-074: a negative first-box distance puts the boxes beside the grid.
    let mut shape = GridShape {
        pit_first_m: MIN_PIT_FIRST_M,
        ..GridShape::default()
    };
    assert_eq!(shape.check(), Ok(()));
    shape.pit_first_m = MIN_PIT_FIRST_M - 1.0;
    assert_eq!(
        shape.check(),
        Err(GridError::BadDistance("pitFirstM", MIN_PIT_FIRST_M - 1.0))
    );
}

#[test]
fn nudges_are_left_out_of_a_save_until_one_is_set() {
    let mut design = GridDesign::default();
    let plain = serde_json::to_value(design).unwrap();
    assert!(plain.get("slotNudges").is_none());
    assert!(plain.get("boxNudges").is_none());
    design.shape.box_nudges[2].lateral_m = 1.5;
    let saved = serde_json::to_value(design).unwrap();
    assert!(saved.get("slotNudges").is_none());
    let back: GridDesign = serde_json::from_value(saved).unwrap();
    assert_eq!(back, design);
}

#[test]
fn a_nudge_out_of_its_limits_fails_the_design() {
    let mut design = GridDesign::default();
    design.shape.slot_nudges[0].along_m = 1000.0;
    assert_eq!(
        design.check(),
        Err(GridError::BadDistance("alongM", 1000.0))
    );
}

#[test]
fn every_box_size_is_checked_against_its_limits() {
    // Sizes at their limits fit when the spacings are at their widest.
    type Set = fn(&mut GridShape, f64);
    let fields: [(&str, Set, f64); 4] = [
        ("slotLengthM", |s, v| s.slot_length_m = v, MAX_SLOT_LENGTH_M),
        ("slotWidthM", |s, v| s.slot_width_m = v, MAX_SLOT_WIDTH_M),
        ("boxLengthM", |s, v| s.box_length_m = v, MAX_BOX_LENGTH_M),
        ("boxWidthM", |s, v| s.box_width_m = v, MAX_BOX_WIDTH_M),
    ];
    for (name, set, max) in fields {
        let mut shape = GridShape {
            row_gap_m: MAX_ROW_GAP_M,
            column_gap_m: MAX_COLUMN_GAP_M,
            pit_spacing_m: MAX_PIT_SPACING_M,
            ..GridShape::default()
        };
        set(&mut shape, max);
        assert_eq!(shape.check(), Ok(()), "{name} at its limit");
        set(&mut shape, max + 1.0);
        assert_eq!(shape.check(), Err(GridError::BadDistance(name, max + 1.0)));
        set(&mut shape, f64::NAN);
        assert!(shape.check().is_err(), "{name} NaN");
    }
}

#[test]
fn an_overlap_fails_the_design_with_a_sentence() {
    let mut design = GridDesign::default();
    design.shape.slot_length_m = MAX_SLOT_LENGTH_M;
    design.shape.row_gap_m = MIN_ROW_GAP_M;
    design.shape.stagger_m = 0.0;
    let text = design.check().unwrap_err().to_string();
    assert!(text.contains("slot length") && text.ends_with("would overlap."));
}

#[test]
fn a_save_without_box_sizes_reads_with_the_default_sizes() {
    let read: GridDesign = serde_json::from_str(r#"{"slots": 6}"#).unwrap();
    assert_eq!(read.shape.slot_length_m, DEFAULT_SLOT_LENGTH_M);
    assert_eq!(read.shape.box_width_m, DEFAULT_BOX_WIDTH_M);
}
