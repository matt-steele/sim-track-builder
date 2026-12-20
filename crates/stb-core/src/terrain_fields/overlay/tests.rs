//! Unit tests for the parent module.
use super::*;
use crate::terrain::GridSpec;

/// A 3 x 3 grid at 2 m spacing, level at 5 m, and a field of 1s.
fn grid() -> (Heightfield, Field) {
    let spec = GridSpec {
        origin_x: 10.0,
        origin_z: 20.0,
        spacing_m: 2.0,
        cols: 3,
        rows: 3,
    };
    (
        Heightfield::flat(spec, 5.0).unwrap(),
        Field::new(spec, vec![1.0; 9]),
    )
}

#[test]
fn kinds_come_from_their_names() {
    assert_eq!(
        OverlayKind::from_name("wetness"),
        Some(OverlayKind::Wetness)
    );
    assert_eq!(OverlayKind::from_name("sun"), Some(OverlayKind::Sun));
    assert_eq!(OverlayKind::from_name("rock"), None);
}

#[test]
fn mix_runs_from_one_colour_to_the_other() {
    assert_eq!(mix([0.0, 0.0, 0.0], [1.0, 2.0, 4.0], 0.5), [0.5, 1.0, 2.0]);
}

#[test]
fn wetness_goes_from_tan_to_blue_and_clamps() {
    let dry = ramp_colour(OverlayKind::Wetness, -10.0);
    let wet = ramp_colour(OverlayKind::Wetness, 100.0);
    assert_eq!(dry, [DRY_RGB[0], DRY_RGB[1], DRY_RGB[2], OVERLAY_ALPHA]);
    assert_eq!(wet, [WET_RGB[0], WET_RGB[1], WET_RGB[2], OVERLAY_ALPHA]);
}

#[test]
fn sun_is_blue_when_shaded_white_when_level_and_orange_when_sunny() {
    assert_eq!(ramp_colour(OverlayKind::Sun, 0.0)[..3], SHADED_RGB);
    assert_eq!(ramp_colour(OverlayKind::Sun, 1.0)[..3], LEVEL_RGB);
    assert_eq!(ramp_colour(OverlayKind::Sun, 9.0)[..3], SUNNY_RGB);
}

#[test]
fn the_mesh_has_a_lifted_vertex_per_node_and_two_triangles_per_cell() {
    let (ground, field) = grid();
    let mesh = overlay_mesh(&ground, &field, OverlayKind::Sun, &|_, _| true);
    assert_eq!(mesh.positions.len(), 9);
    assert_eq!(mesh.colours.len(), 9);
    assert_eq!(mesh.indices.len(), 4 * 6);
    assert_eq!(mesh.positions[4], [12.0, 5.4, 22.0]);
}

#[test]
fn cells_with_a_dropped_corner_are_left_out() {
    let (ground, field) = grid();
    // Drop the node at x = 10, z = 20: only the first cell touches it.
    let mesh = overlay_mesh(&ground, &field, OverlayKind::Sun, &|x, z| {
        (x, z) != (10.0, 20.0)
    });
    assert_eq!(mesh.indices.len(), 3 * 6);
}

#[test]
fn triangles_face_up() {
    let (ground, field) = grid();
    let mesh = overlay_mesh(&ground, &field, OverlayKind::Sun, &|_, _| true);
    let at = |i: u32| mesh.positions[i as usize];
    let (first, second, third) = (
        at(mesh.indices[0]),
        at(mesh.indices[1]),
        at(mesh.indices[2]),
    );
    let across = [second[0] - first[0], second[2] - first[2]];
    let down = [third[0] - first[0], third[2] - first[2]];
    // Winding looking down -Y: the plan cross product's sign for Godot's front face.
    assert!(across[0] * down[1] - across[1] * down[0] < 0.0);
}
