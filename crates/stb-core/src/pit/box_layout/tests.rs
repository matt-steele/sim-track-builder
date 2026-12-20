use super::*;
use crate::pit::PitLaneSpec;

#[test]
fn boxes_map_to_rows_and_columns() {
    // One column: every box is its own row, in column 0.
    assert_eq!((row_of(3, 1), column_of(3, 1)), (3, 0));
    // Two columns: P1 P2 share row 0, P3 P4 row 1.
    assert_eq!((row_of(0, 2), column_of(0, 2)), (0, 0));
    assert_eq!((row_of(1, 2), column_of(1, 2)), (0, 1));
    assert_eq!((row_of(2, 2), column_of(2, 2)), (1, 0));
    // A zero column count reads as one rather than dividing by zero.
    assert_eq!((row_of(2, 0), column_of(2, 0)), (2, 0));
}

#[test]
fn rows_hold_as_many_boxes_as_columns() {
    assert_eq!(boxes_in_rows(4, 1), 4);
    assert_eq!(boxes_in_rows(4, 2), 8);
    assert_eq!(boxes_in_rows(4, 0), 4);
}

#[test]
fn column_shares_come_from_the_list() {
    assert_eq!(column_share(0), COLUMN_SHARES[0]);
    assert_eq!(column_share(1), COLUMN_SHARES[1]);
    assert_eq!(column_share(9), COLUMN_SHARES[MAX_COLUMNS - 1]);
    const { assert!(ACTIVE_COLUMNS <= MAX_COLUMNS) };
}

#[test]
fn corners_follow_the_box_size_and_heading() {
    // Facing +x: length runs along x, width along y (the lane's left is +y).
    let pose = Pose {
        x: 10.0,
        y: 5.0,
        heading: 0.0,
    };
    let c = box_corners(&pose, 6.0, 4.0);
    let xs: Vec<f64> = c.iter().map(|p| p.0).collect();
    let ys: Vec<f64> = c.iter().map(|p| p.1).collect();
    assert!(
        xs.iter()
            .all(|x| (x - 7.0).abs() < 1e-9 || (x - 13.0).abs() < 1e-9)
    );
    assert!(
        ys.iter()
            .all(|y| (y - 3.0).abs() < 1e-9 || (y - 7.0).abs() < 1e-9)
    );
    // Turned a quarter turn the same box is long in y.
    let turned = Pose {
        heading: std::f64::consts::FRAC_PI_2,
        ..pose
    };
    let t = box_corners(&turned, 6.0, 4.0);
    let (min_y, max_y) = t.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| {
        (lo.min(p.1), hi.max(p.1))
    });
    assert!((max_y - min_y - 6.0).abs() < 1e-9);
}

/// A lane with these row spacing and box size.
fn lane(spacing_m: f64, length_m: f64, width_m: f64) -> PitLaneSpec {
    let mut spec = PitLaneSpec::beside("e1", 300.0, crate::pit::Side::Right);
    spec.boxes.spacing_m = spacing_m;
    spec.markings.box_length_m = length_m;
    spec.markings.box_width_m = width_m;
    spec
}

#[test]
fn an_old_box_size_is_fitted_not_refused() {
    let ids = vec!["e1".to_owned()];
    // Zero reads as the default; the box is shortened to leave the least gap at 5 m spacing.
    let mut old = lane(5.0, 0.0, 0.0);
    old.migrate_box_size();
    assert_eq!(old.markings.box_width_m, DEFAULT_BOX_WIDTH_M);
    assert_eq!(old.markings.box_length_m, 5.0 - MIN_BOX_GAP_M);
    assert_eq!(old.boxes.spacing_m, 5.0);
    assert_eq!(old.check(&ids), Ok(()));
    // Out-of-range sizes are clamped.
    let mut big = lane(40.0, 30.0, 20.0);
    big.migrate_box_size();
    assert_eq!(big.markings.box_length_m, *BOX_LENGTH_RANGE_M.end());
    assert_eq!(big.markings.box_width_m, *BOX_WIDTH_RANGE_M.end());
    // A size already fine is left alone.
    let mut fine = lane(10.0, 6.0, 3.5);
    fine.migrate_box_size();
    assert_eq!(
        (fine.markings.box_length_m, fine.markings.box_width_m),
        (6.0, 3.5)
    );
}

#[test]
fn rows_used_rounds_up_to_whole_rows() {
    assert_eq!(rows_used(5, 2), 3);
    assert_eq!(rows_used(4, 2), 2);
    assert_eq!(rows_used(0, 2), 0);
    assert_eq!(rows_used(3, 0), 3);
}

#[test]
fn the_column_pitch_is_the_closest_two_columns_and_a_whole_lane_for_one() {
    assert!((column_pitch_share(1) - 2.0).abs() < 1e-12);
    let gap = (COLUMN_SHARES[0] - COLUMN_SHARES[1]).abs();
    assert!((column_pitch_share(2) - gap).abs() < 1e-12);
    // More columns than the table holds read as all of them.
    assert!((column_pitch_share(9) - gap).abs() < 1e-12);
    assert_eq!(DEFAULT_COLUMNS, 1);
}

#[test]
fn a_saved_two_column_lane_with_wide_boxes_opens_with_narrower_ones() {
    let mut spec = PitLaneSpec::beside("e1", 300.0, crate::pit::Side::Left);
    spec.boxes.columns = 2;
    spec.markings.box_width_m = *BOX_WIDTH_RANGE_M.end();
    spec.migrate_box_size();
    assert!(spec.markings.box_width_m + MIN_BOX_GAP_M <= spec.column_pitch_m() + 1e-9);
    // A single column keeps its width.
    spec.boxes.columns = 1;
    spec.markings.box_width_m = *BOX_WIDTH_RANGE_M.end();
    spec.migrate_box_size();
    assert_eq!(spec.markings.box_width_m, *BOX_WIDTH_RANGE_M.end());
}

#[test]
fn a_one_column_lane_keeps_boxes_as_wide_as_its_lane() {
    let mut spec = PitLaneSpec::beside("e1", 300.0, crate::pit::Side::Left);
    // A lane no wider than its box plus the gap: only a second column would narrow it.
    let wide = *BOX_WIDTH_RANGE_M.end();
    spec.elements[0].spec.set_width_m(wide);
    spec.markings.box_width_m = wide;
    spec.migrate_box_size();
    assert_eq!(spec.markings.box_width_m, wide);
    spec.boxes.columns = 2;
    spec.migrate_box_size();
    assert!(spec.markings.box_width_m < wide);
}
