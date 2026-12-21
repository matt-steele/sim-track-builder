//! Unit tests for the parent module.
use super::*;
use crate::wall::WallKind;

/// Sections of a wall along +x from 0 to `length` m, its road side at z = 0 and its
/// far face at z = 0.5, one per metre, on the level.
fn straight(length: usize) -> Vec<WallSection> {
    (0..=length)
        .map(|i| WallSection {
            near: Vec3::new(i as f64, 0.0, 0.0),
            far: Vec3::new(i as f64, 0.0, 0.5),
            along_m: i as f64,
        })
        .collect()
}

/// Every triangle of `mesh` as three points.
fn triangles(mesh: &Mesh) -> Vec<[Vec3; 3]> {
    let p = |i: u16| {
        let [x, y, z] = mesh.vertices[i as usize].position.map(f64::from);
        Vec3::new(x, y, z)
    };
    mesh.indices
        .chunks(3)
        .map(|t| [p(t[0]), p(t[1]), p(t[2])])
        .collect()
}

#[test]
fn a_wall_is_a_closed_box_standing_on_the_ground() {
    let meshes = wall_meshes(WallKind::Concrete, &straight(4), 1.0, &|_| 2.0, 7, 60_000);
    assert_eq!(meshes.len(), 1);
    let mesh = &meshes[0];
    assert_eq!(
        (mesh.material, mesh.cast_shadows, mesh.visible),
        (7, true, true)
    );
    // Three faces of 2 x 5 vertices, two caps of 4.
    assert_eq!(mesh.vertices.len(), 3 * 2 * 5 + 2 * 4);
    // Three faces of 4 quads, two caps: 14 quads, 28 triangles.
    assert_eq!(mesh.indices.len(), 28 * 3);
    // Foot sunk under the ground, top the height above it.
    let ys: Vec<f32> = mesh.vertices.iter().map(|v| v.position[1]).collect();
    let low = ys.iter().copied().fold(f32::MAX, f32::min);
    let high = ys.iter().copied().fold(f32::MIN, f32::max);
    assert!((f64::from(low) - (2.0 - WALL_SINK_M)).abs() < 1e-6);
    assert!((f64::from(high) - 3.0).abs() < 1e-6);
}

#[test]
fn every_triangle_faces_out_of_the_wall() {
    let mesh = &wall_meshes(WallKind::Concrete, &straight(3), 1.0, &|_| 0.0, 0, 60_000)[0];
    // The box's middle: every front face points away from it.
    let centre = Vec3::new(1.5, 0.35, 0.25);
    for [a, b, c] in triangles(mesh) {
        let normal = (b - a).cross(c - a);
        let middle = (a + b + c) * (1.0 / 3.0);
        assert!(normal.dot(middle - centre) > 0.0, "{a:?} {b:?} {c:?}");
    }
}

#[test]
fn the_wall_rises_with_the_higher_side_of_sloping_ground() {
    // Ground rising 1 m per metre towards the far face.
    let mesh = &wall_meshes(
        WallKind::Concrete,
        &straight(2),
        1.0,
        &|p| p.z * 2.0,
        0,
        60_000,
    )[0];
    let high = mesh
        .vertices
        .iter()
        .map(|v| v.position[1])
        .fold(f32::MIN, f32::max);
    let low = mesh
        .vertices
        .iter()
        .map(|v| v.position[1])
        .fold(f32::MAX, f32::min);
    assert!((f64::from(high) - 2.0).abs() < 1e-6);
    assert!((f64::from(low) + WALL_SINK_M).abs() < 1e-6);
}

#[test]
fn a_long_wall_is_cut_under_the_vertex_limit_with_no_gap() {
    let limit = 8 + 6 * 10;
    let meshes = wall_meshes(WallKind::Concrete, &straight(25), 1.0, &|_| 0.0, 0, limit);
    assert!(meshes.len() > 1);
    for m in &meshes {
        assert!(m.vertices.len() <= limit, "{}", m.vertices.len());
    }
    // Each chunk starts where the one before ended.
    let ends = |m: &Mesh| {
        let xs: Vec<f32> = m.vertices.iter().map(|v| v.position[0]).collect();
        (
            xs.iter().copied().fold(f32::MAX, f32::min),
            xs.iter().copied().fold(f32::MIN, f32::max),
        )
    };
    for pair in meshes.windows(2) {
        assert_eq!(ends(&pair[0]).1, ends(&pair[1]).0);
    }
    assert_eq!(ends(&meshes[meshes.len() - 1]).1, 25.0);
}

#[test]
fn too_few_sections_make_no_wall() {
    assert!(wall_meshes(WallKind::Concrete, &straight(0), 1.0, &|_| 0.0, 0, 60_000).is_empty());
}

#[test]
fn texture_coordinates_follow_the_wall() {
    let mesh = &wall_meshes(WallKind::Concrete, &straight(4), 1.0, &|_| 0.0, 0, 60_000)[0];
    let max_u = mesh
        .vertices
        .iter()
        .map(|v| v.uv[0])
        .fold(f32::MIN, f32::max);
    assert!((f64::from(max_u) - 4.0 / WALL_TILE_M).abs() < 1e-6);
    // Normals are unit length.
    for v in &mesh.vertices {
        let [x, y, z] = v.normal;
        assert!(((x * x + y * y + z * z).sqrt() - 1.0).abs() < 1e-5);
    }
}

#[test]
fn a_tyre_walls_faces_use_their_own_bands_of_the_texture() {
    let mesh = &wall_meshes(WallKind::TyreWall, &straight(4), 1.2, &|_| 0.0, 0, 60_000)[0];
    // Sides use the top half of the texture at any height, the top face the bottom half.
    let (mut side_max, mut top_min) = (0.0_f32, 1.0_f32);
    for v in &mesh.vertices {
        if v.normal[1] > 0.5 {
            top_min = top_min.min(v.uv[1]);
        } else {
            side_max = side_max.max(v.uv[1]);
        }
    }
    assert!((side_max - 0.5).abs() < 1e-6);
    assert!((top_min - 0.5).abs() < 1e-6);
    // Along the wall, a repeat is the kind's own length.
    let max_u = mesh
        .vertices
        .iter()
        .map(|v| v.uv[0])
        .fold(f32::MIN, f32::max);
    assert!((f64::from(max_u) - 4.0 / WallKind::TyreWall.tile_m()).abs() < 1e-6);
}

#[test]
fn armco_repeats_once_per_post_spacing() {
    let mesh = &wall_meshes(WallKind::Armco, &straight(6), 0.9, &|_| 0.0, 0, 60_000)[0];
    let max_u = mesh
        .vertices
        .iter()
        .map(|v| v.uv[0])
        .fold(f32::MIN, f32::max);
    assert!((f64::from(max_u) - 6.0 / 3.0).abs() < 1e-6);
}
