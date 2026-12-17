//! Unit tests for beam meshes.

use super::*;
use crate::pit::{Beam, Part};

/// A 2 m wide, 1 m tall beam along +x made of `n` sections a metre apart.
fn beam(n: usize) -> Beam {
    let sections = (0..n)
        .map(|i| {
            let x = i as f64;
            [
                Vec3::new(x, 1.0, 1.0),
                Vec3::new(x, 1.0, -1.0),
                Vec3::new(x, 0.0, -1.0),
                Vec3::new(x, 0.0, 1.0),
            ]
        })
        .collect();
    Beam {
        part: Part::Parapet,
        sections,
    }
}

#[test]
fn fewer_than_two_sections_make_no_mesh() {
    assert!(beam_meshes(&beam(1), 0, 1000).is_empty());
}

#[test]
fn a_beam_has_four_faces_a_step_and_a_cap_at_each_end() {
    let meshes = beam_meshes(&beam(3), 4, 1000);
    assert_eq!(meshes.len(), 1);
    let mesh = &meshes[0];
    assert_eq!(mesh.vertices.len(), 2 * STEP_VERTICES + CAP_VERTICES);
    assert_eq!(mesh.indices.len(), (2 * 4 + 2) * 6);
    assert_eq!(mesh.material, 4);
}

#[test]
fn every_face_points_away_from_the_inside_and_is_wound_to_match() {
    let mesh = &beam_meshes(&beam(2), 0, 1000)[0];
    let inside = Vec3::new(0.5, 0.5, 0.0);
    let at = |i: u16| {
        let p = mesh.vertices[usize::from(i)].position;
        Vec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]))
    };
    for tri in mesh.indices.chunks(3) {
        let (a, b, c) = (at(tri[0]), at(tri[1]), at(tri[2]));
        let facing = (b - a).cross(c - a);
        // AC's front face points out of the box.
        assert!(facing.dot(a - inside) > 0.0, "{tri:?} faces in");
    }
    for v in &mesh.vertices {
        let n = Vec3::new(
            f64::from(v.normal[0]),
            f64::from(v.normal[1]),
            f64::from(v.normal[2]),
        );
        assert!((n.length() - 1.0).abs() < 1e-5);
    }
}

#[test]
fn a_long_beam_is_cut_into_meshes_under_the_limit() {
    let meshes = beam_meshes(&beam(20), 0, 100);
    assert!(meshes.len() > 1);
    assert!(meshes.iter().all(|m| m.vertices.len() <= 100));
    // Texture distance keeps running across the cut.
    let last = &meshes[meshes.len() - 1];
    assert!(last.vertices.iter().any(|v| v.uv[0] > 4.0));
}
