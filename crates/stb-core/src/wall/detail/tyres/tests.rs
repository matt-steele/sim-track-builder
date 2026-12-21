//! Unit tests for the parent module.
use super::super::frame::frames;
use super::*;
use crate::wall::WallSection;

/// Frames of a level wall `length` m long and `width` m across.
fn level(length: i32, width: f64) -> Vec<Frame> {
    let sections: Vec<WallSection> = (0..=length)
        .map(|i| WallSection {
            near: Vec3::new(f64::from(i), 0.0, 0.0),
            far: Vec3::new(f64::from(i), 0.0, width),
            along_m: f64::from(i),
        })
        .collect();
    frames(&sections, 1.0, &|_| 0.0)
}

#[test]
fn stacks_are_four_or_five_tyres_tall_for_a_metre_and_clamped() {
    assert_eq!(stack_count(1.0), 5);
    assert_eq!(stack_count(0.88), 4);
    assert_eq!(stack_count(0.01), 1);
    assert_eq!(stack_count(50.0), MAX_STACK);
}

#[test]
fn sheet_texture_is_the_sheet_band() {
    assert!((sheet_uv(4.0, (0.0, 0.0)).0 - 1.0).abs() < 1e-9);
    assert!((sheet_uv(0.0, (0.0, 0.0)).1 - SHEET_V).abs() < 1e-9);
}

#[test]
fn the_sheet_is_a_plate_a_step_and_bolt_rows() {
    let pieces = sheet(&level(3, 2.0));
    // 3 plates; bolts at 0.5 m pitch from 0.5 to 2.5 m: 5 columns of 3 rows.
    assert_eq!(pieces.len(), 3 + 5 * BOLT_ROWS);
}

#[test]
fn bolts_stand_proud_of_the_face() {
    let bolts = bolts(&level(2, 2.0));
    assert!(!bolts.is_empty());
    assert!(bolts[0].vertices.iter().any(|v| v.position[2] < 0.0));
}

#[test]
fn a_stack_has_rings_for_each_tyre_and_a_top() {
    let piece = stack(Vec3::new(0.0, 0.0, 0.0), 4, 0.25, 1.0);
    // 12 rings: 11 strips of quads, then the top fan.
    assert_eq!(piece.vertices.len(), 11 * STACK_SIDES * 4 + STACK_SIDES * 3);
    let top = piece
        .vertices
        .iter()
        .map(|v| v.position[1])
        .fold(0.0_f32, f32::max);
    assert!((top - 1.0).abs() < 1e-5);
}

#[test]
fn rows_alternate_and_stand_on_the_ground() {
    let frames = level(6, 2.0);
    let pieces = pieces(&frames, 1.0, &|_| 0.5);
    // 3 rows of 2.0 m (width - sheet) / 0.62 m.
    let stacks = pieces.iter().filter(|p| p.vertices.len() > 100).count();
    assert!(stacks >= 3 * 8);
    let low = pieces
        .iter()
        .filter(|p| p.vertices.len() > 100)
        .flat_map(|p| p.vertices.iter().map(|v| v.position[1]))
        .fold(f32::MAX, f32::min);
    assert!((low - 0.5).abs() < 1e-5);
}
