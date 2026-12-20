//! Unit tests for the parent module.
use super::*;

/// Asserts two distances agree to a micrometre.
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} != {b}");
}

#[test]
fn the_default_grid_is_two_staggered_columns_pole_left() {
    // Slot k sits 8 + 4k m back, alternating 3 m left and 3 m right.
    let shape = GridShape::default();
    for slot in 0..12 {
        let (behind, lateral) = shape.slot_offset(slot);
        near(behind, 8.0 + slot as f64 * 4.0);
        near(lateral, if slot % 2 == 0 { 3.0 } else { -3.0 });
    }
    assert_eq!(shape.column_of(5), 1);
}

#[test]
fn pole_right_mirrors_the_grid() {
    let shape = GridShape {
        pole_side: Side::Right,
        ..GridShape::default()
    };
    near(shape.slot_offset(0).1, -3.0);
    near(shape.slot_offset(1).1, 3.0);
}

#[test]
fn rows_side_by_side_without_stagger() {
    // Three abreast, unstaggered: each row of three is level.
    let shape = GridShape {
        columns: 3,
        row_style: RowStyle::SideBySide,
        column_gap_m: 4.0,
        ..GridShape::default()
    };
    let row: Vec<_> = (0..3).map(|s| shape.slot_offset(s)).collect();
    for (behind, _) in &row {
        near(*behind, 8.0);
    }
    near(row[0].1, 4.0);
    near(row[1].1, 0.0);
    near(row[2].1, -4.0);
    // The next row is a row gap back, starting again on the pole side.
    let (behind, lateral) = shape.slot_offset(3);
    near(behind, 16.0);
    near(lateral, 4.0);
}

#[test]
fn single_file_runs_down_the_centreline() {
    let shape = GridShape {
        columns: 1,
        ..GridShape::default()
    };
    for slot in 0..4 {
        let (behind, lateral) = shape.slot_offset(slot);
        near(behind, 8.0 + slot as f64 * 8.0);
        near(lateral, 0.0);
    }
}

#[test]
fn grid_depth_is_the_deepest_slot() {
    let shape = GridShape::default();
    near(shape.grid_depth(0), 8.0);
    near(shape.grid_depth(1), 8.0);
    near(shape.grid_depth(12), 52.0);
    // Unstaggered, the back row is level, so its first slot sets the depth.
    let level = GridShape {
        row_style: RowStyle::SideBySide,
        ..GridShape::default()
    };
    near(level.grid_depth(4), 16.0);
}

#[test]
fn pit_boxes_run_ahead_and_beside_the_road() {
    let shape = GridShape::default();
    near(shape.pit_ahead(0), 20.0);
    near(shape.pit_ahead(3), 44.0);
    near(shape.pits_reach(12), 108.0);
    near(shape.pits_reach(0), 20.0);
    // Right of a road 5 m to the left edge and 6 m to the right: 16 m right.
    near(shape.pit_lateral(0, 5.0, 6.0), -16.0);
    let left = GridShape {
        pit_side: Side::Left,
        ..GridShape::default()
    };
    near(left.pit_lateral(0, 5.0, 6.0), 15.0);
}

#[test]
fn a_nudged_slot_moves_along_and_across_and_the_rest_stay() {
    let mut shape = GridShape::default();
    let (behind, lateral) = shape.slot_offset(2);
    shape.slot_nudges[2] = super::super::Nudge {
        along_m: 3.0,
        lateral_m: -1.5,
    };
    let (moved_behind, moved_lateral) = shape.slot_offset(2);
    near(moved_behind, behind - 3.0);
    near(moved_lateral, lateral - 1.5);
    assert_eq!(shape.slot_offset(3), GridShape::default().slot_offset(3));
}

#[test]
fn a_nudged_box_moves_and_the_reaches_follow() {
    let mut shape = GridShape::default();
    shape.box_nudges[1] = super::super::Nudge {
        along_m: 40.0,
        lateral_m: 2.0,
    };
    near(shape.pit_ahead(1), 20.0 + 8.0 + 40.0);
    near(shape.pit_lateral(1, 5.0, 6.0), -16.0 + 2.0);
    // The moved box is now the furthest of the first two.
    near(shape.pits_reach(2), 68.0);
    near(shape.pits_behind(12), 0.0);
    shape.box_nudges[0].along_m = -40.0;
    near(shape.pits_behind(12), 20.0);
}

#[test]
fn a_slot_moved_past_the_line_reaches_ahead_of_it() {
    let mut shape = GridShape::default();
    near(shape.grid_front(12), 0.0);
    shape.slot_nudges[0].along_m = 12.0;
    // Pole is 8 m behind the line, moved 12 m along: 4 m ahead.
    near(shape.grid_front(12), 4.0);
    near(shape.grid_front(0), 0.0);
}

#[test]
fn pit_boxes_behind_the_line_sit_beside_the_grid() {
    // T-074: the first box 40 m behind the line, 8 m apart: boxes at -40, -32, -24.
    let shape = GridShape {
        pit_first_m: -40.0,
        ..GridShape::default()
    };
    near(shape.pit_ahead(0), -40.0);
    near(shape.pits_reach(3), -24.0);
    near(shape.pits_behind(3), 40.0);
    // Boxes at or past the line need no room behind it.
    near(GridShape::default().pits_behind(3), 0.0);
}

#[test]
fn the_stagger_distance_drops_the_second_column_back_by_that_much() {
    // Slot 1 (second column) is the stagger behind the pole row; slot 2 is a row on.
    let shape = GridShape {
        stagger_m: 2.5,
        ..GridShape::default()
    };
    near(shape.slot_offset(0).0, 8.0);
    near(shape.slot_offset(1).0, 10.5);
    near(shape.slot_offset(2).0, 16.0);
    near(shape.slot_offset(3).0, 18.5);
}

#[test]
fn no_stagger_puts_the_columns_level_and_side_by_side_ignores_it() {
    let level = GridShape {
        stagger_m: 0.0,
        ..GridShape::default()
    };
    near(level.slot_offset(1).0, level.slot_offset(0).0);
    let side_by_side = GridShape {
        row_style: RowStyle::SideBySide,
        ..GridShape::default()
    };
    near(side_by_side.slot_offset(1).0, side_by_side.slot_offset(0).0);
}

#[test]
fn only_even_numbered_columns_drop_back_with_three_columns() {
    let shape = GridShape {
        columns: 3,
        stagger_m: 3.0,
        ..GridShape::default()
    };
    near(shape.slot_offset(0).0, 8.0);
    near(shape.slot_offset(1).0, 11.0);
    near(shape.slot_offset(2).0, 8.0);
}

#[test]
fn the_legacy_stagger_is_an_equal_share_of_the_row_gap() {
    near(GridShape::default().legacy_stagger_m(), 4.0);
    let wide = GridShape {
        row_gap_m: 12.0,
        ..GridShape::default()
    };
    near(wide.legacy_stagger_m(), 6.0);
    let single = GridShape {
        columns: 1,
        ..GridShape::default()
    };
    near(single.legacy_stagger_m(), 4.0);
}
