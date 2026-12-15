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
    near(shape.pit_lateral(5.0, 6.0), -16.0);
    let left = GridShape {
        pit_side: Side::Left,
        ..GridShape::default()
    };
    near(left.pit_lateral(5.0, 6.0), 15.0);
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
    near(shape.pits_behind(), 40.0);
    // Boxes at or past the line need no room behind it.
    near(GridShape::default().pits_behind(), 0.0);
}
