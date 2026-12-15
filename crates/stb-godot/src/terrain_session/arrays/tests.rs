//! Unit tests for the parent module.
use super::*;
use stb_core::kn5::Vertex;

/// The Y component of a triangle's face normal for the given index order.
fn face_y(p: &[[f32; 3]], tri: &[i32]) -> f32 {
    let at = |i: i32| p[i as usize];
    let (p0, p1, p2) = (at(tri[0]), at(tri[1]), at(tri[2]));
    let (e1, e2) = (
        [p1[0] - p0[0], p1[2] - p0[2]],
        [p2[0] - p0[0], p2[2] - p0[2]],
    );
    e1[1] * e2[0] - e1[0] * e2[1]
}

/// A straight road east along z = 0, 10 m wide, with `n` samples 5 m apart.
fn road(n: usize) -> Vec<RoadSample> {
    (0..n)
        .map(|i| RoadSample {
            position: Vec3::new(i as f64 * 5.0, 0.0, 0.0),
            half_width_m: 5.0,
            cross_slope: 0.0,
        })
        .collect()
}

/// A level vertex at (x, 0, z) with UV (x, z).
fn vertex(x: f32, z: f32) -> Vertex {
    Vertex {
        position: [x, 0.0, z],
        normal: [0.0, 1.0, 0.0],
        uv: [x, z],
        tangent: [1.0, 0.0, 0.0],
    }
}

/// A one-triangle mesh in kn5 (up-facing) order.
fn triangle() -> Mesh {
    Mesh {
        cast_shadows: false,
        visible: true,
        transparent: false,
        vertices: vec![vertex(0.0, 0.0), vertex(1.0, 0.0), vertex(0.0, 1.0)],
        indices: vec![0, 2, 1],
        material: 0,
        layer: 0,
        lod_in: 0.0,
        lod_out: 0.0,
        bounds_center: [0.0; 3],
        bounds_radius: 1.0,
        renderable: true,
    }
}

#[test]
fn from_mesh_copies_vertices_and_reverses_winding() {
    // The up-facing triangle (0, 2, 1) comes out as (0, 1, 2).
    let a = MeshArrays::from_mesh(&triangle());
    assert_eq!(a.positions[2], [0.0, 0.0, 1.0]);
    assert_eq!(a.normals[0], [0.0, 1.0, 0.0]);
    assert_eq!(a.uvs[1], [1.0, 0.0]);
    assert_eq!(a.indices, vec![0, 1, 2]);
    // The kn5 order faced up; the Godot order is its mirror.
    assert!(face_y(&a.positions, &[0, 2, 1]) > 0.0);
    assert!(face_y(&a.positions, &a.indices) < 0.0);
}

#[test]
fn road_strip_spans_edge_to_edge_in_godot_winding() {
    // Three samples: six vertices, four triangles, all mirrored from up-facing.
    let a = road_arrays(&road(3));
    assert_eq!(a.positions.len(), 6);
    assert_eq!(a.indices.len(), 12);
    // Driving east, left is north (-Z): the first vertex is at z = -5.
    assert_eq!(a.positions[0], [0.0, 0.0, -5.0]);
    assert_eq!(a.positions[1], [0.0, 0.0, 5.0]);
    assert!(a.indices.chunks(3).all(|t| face_y(&a.positions, t) < 0.0));
    // V runs along the road (sample 2 is 10 m along, one repeat); U runs across it.
    assert_eq!(a.uvs[4], [0.0, 1.0]);
    assert_eq!(a.uvs[5], [1.0, 1.0]);
    assert!(a.normals.iter().all(|n| *n == [0.0, 1.0, 0.0]));
}

#[test]
fn road_strip_needs_two_samples() {
    // No segment to draw from zero or one sample.
    assert_eq!(road_arrays(&[]), MeshArrays::default());
    assert_eq!(road_arrays(&road(1)), MeshArrays::default());
}

#[test]
fn godot_winding_drops_a_partial_triangle() {
    // A trailing index that does not complete a triangle is ignored.
    assert_eq!(godot_winding([0, 1, 2, 3].into_iter()), vec![0, 2, 1]);
}
