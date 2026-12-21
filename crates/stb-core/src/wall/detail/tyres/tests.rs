//! Unit tests for the parent module.
use super::super::frame::frames;
use super::*;
use crate::wall::WallSection;

/// Most vertices a metre of tyre wall may cost: AC draws it all, so a long run must stay light.
const MAX_VERTICES_PER_M: usize = 800;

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
fn a_full_stack_draws_every_tyre_and_a_plain_one_only_its_top() {
    let at = Vec3::new(0.0, 0.0, 0.0);
    let full = stack(at, (4, 0.25), 1.0, Exposure::Full);
    let top = stack(at, (4, 0.25), 1.0, Exposure::Top);
    // Full: 9 rings in 8 strips; top tyre: 3 rings in 2 strips; each then has its top fan.
    assert_eq!(full.vertices.len(), 8 * STACK_SIDES * 4 + STACK_SIDES * 3);
    assert_eq!(top.vertices.len(), 2 * STACK_SIDES * 4 + STACK_SIDES * 3);
    let high = |p: &Piece| {
        p.vertices
            .iter()
            .map(|v| v.position[1])
            .fold(0.0_f32, f32::max)
    };
    assert!((high(&full) - 1.0).abs() < 1e-5 && (high(&top) - 1.0).abs() < 1e-5);
    // No strip is flat: no two neighbouring rings share a height.
    assert!(
        full.vertices
            .chunks(4)
            .take(8 * STACK_SIDES)
            .all(|q| (q[0].position[1] - q[2].position[1]).abs() > 1e-6)
    );
}

#[test]
fn a_tyre_wall_stays_under_the_vertex_budget_a_metre() {
    let metres = 100;
    let pieces = pieces(&level(metres, 2.0), 1.0, &|_| 0.0);
    let vertices: usize = pieces.iter().map(|p| p.vertices.len()).sum();
    assert!(
        vertices <= MAX_VERTICES_PER_M * metres as usize,
        "{} vertices a metre",
        vertices / metres as usize
    );
}

#[test]
fn rows_alternate_and_stand_on_the_ground() {
    let frames = level(6, 2.0);
    let pieces = pieces(&frames, 1.0, &|_| 0.5);
    // 3 rows of 2.0 m (width - sheet) / 0.62 m.
    let stacks = pieces.iter().filter(|p| p.vertices.len() > 60).count();
    assert!(stacks >= 3 * 8);
    let low = pieces
        .iter()
        .filter(|p| p.vertices.len() > 60)
        .flat_map(|p| p.vertices.iter().map(|v| v.position[1]))
        .fold(f32::MAX, f32::min);
    assert!((low - 0.5).abs() < 1e-5);
}

#[test]
fn a_facing_stack_draws_every_tyre_on_its_side_only() {
    let at = Vec3::new(0.0, 0.0, 0.0);
    let toward = Vec3::new(0.0, 0.0, 1.0);
    let back = stack(at, (4, 0.25), 1.0, Exposure::Facing(toward));
    // 8 strips of the 4 sides that look toward +z, then the top fan.
    assert_eq!(
        back.vertices.len(),
        8 * (STACK_SIDES / 2) * 4 + STACK_SIDES * 3
    );
    // Every drawn side faces the same way as `toward`.
    let drawn = back.vertices.chunks(4).take(8 * (STACK_SIDES / 2));
    assert!(drawn.into_iter().all(|q| q[0].position[2] >= -1e-5));
}

/// The mean depth of a piece's vertices.
fn centre_z(piece: &Piece) -> f32 {
    piece.vertices.iter().map(|v| v.position[2]).sum::<f32>() / piece.vertices.len() as f32
}

#[test]
fn the_back_row_shows_every_tyre_from_behind() {
    let pieces = pieces(&level(6, 2.0), 1.0, &|_| 0.0);
    // The back row's middle stacks are taller than a top-only stack (88 vertices).
    let back_row = pieces
        .iter()
        .filter(|p| p.vertices.len() > 60 && centre_z(p) > 1.5);
    assert!(back_row.clone().count() > 0);
    assert!(back_row.into_iter().any(|p| p.vertices.len() > 150));
}

#[test]
fn bolt_heads_have_their_own_texture_position_inside_the_side_band() {
    let (u, v) = bolt_uv(2.0, (0.0, 0.0));
    assert!((u - 0.5).abs() < 1e-9 && (v - BOLT_V).abs() < 1e-9);
    // Apart from the sheet's, and still in the side band (the top half).
    assert!(v > SHEET_V && v < 0.5);
    let bolts = bolts(&level(2, 2.0));
    assert!(
        bolts[0]
            .vertices
            .iter()
            .all(|vertex| (f64::from(vertex.uv[1]) - BOLT_V).abs() < 1e-6)
    );
}

#[test]
fn rings_run_from_the_first_drawn_tyre_to_the_top() {
    let all = rings(0, 4, 0.25);
    assert_eq!(all.len(), 1 + 2 * 4);
    assert!((all[0].0).abs() < 1e-9 && (all.last().map_or(0.0, |r| r.0) - 1.0).abs() < 1e-9);
    // Only the top tyre: its foot, middle and top.
    assert_eq!(rings(3, 4, 0.25).len(), 3);
}
