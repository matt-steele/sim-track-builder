//! Unit tests for the parent module.
use super::*;
use crate::scenery::StructureKind;

/// A hoarding 12 m wide, 0.3 deep and 3 high at (10, 20), turned by `degrees`.
fn hoarding(degrees: f64) -> Structure {
    let mut s = Structure::new("s1", StructureKind::Hoarding, 10.0, 20.0);
    s.rotation_deg = degrees;
    s
}

/// The cross product of triangle `t` of `part`.
fn triangle_normal(part: &PlacedPart, t: usize) -> [f32; 3] {
    let [a, b, c] = [0, 1, 2].map(|k| part.positions[part.indices[t * 3 + k] as usize]);
    let (e1, e2) = (
        std::array::from_fn::<f32, 3, _>(|i| b[i] - a[i]),
        std::array::from_fn::<f32, 3, _>(|i| c[i] - a[i]),
    );
    [
        e1[1] * e2[2] - e1[2] * e2[1],
        e1[2] * e2[0] - e1[0] * e2[2],
        e1[0] * e2[1] - e1[1] * e2[0],
    ]
}

#[test]
fn the_panel_is_six_quads_with_a_picture_on_each() {
    let part = sign_panel(&hoarding(0.0), 5.0).unwrap();
    assert_eq!(part.positions.len(), 24);
    assert_eq!(part.indices.len(), 36);
    assert_eq!(part.uvs.iter().filter(|uv| **uv == [0.0, 0.0]).count(), 6);
    let lowest = part.positions.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
    assert!((lowest - 5.0).abs() < 1e-5);
}

#[test]
fn every_triangle_faces_outward_whatever_the_turn() {
    for degrees in [0.0, 33.0, 90.0, 215.0] {
        let part = sign_panel(&hoarding(degrees), 0.0).unwrap();
        for t in 0..12 {
            let cross = triangle_normal(&part, t);
            let n = part.normals[part.indices[t * 3] as usize];
            let along: f32 = cross.iter().zip(n).map(|(c, n)| c * n).sum();
            assert!(along > 0.0, "turn {degrees}, triangle {t}");
        }
    }
}

/// The world x of the vertex of the face with outward normal `normal` whose picture
/// x coordinate is `u`.
fn x_at(part: &PlacedPart, normal: [f32; 3], u: f32) -> f32 {
    let at = (0..part.positions.len())
        .find(|&i| part.normals[i] == normal && part.uvs[i][0] == u)
        .unwrap();
    part.positions[at][0]
}

#[test]
fn the_front_and_back_read_the_right_way_round_for_a_viewer() {
    // Unturned, the front faces north (-z) and its viewer looks south, so the picture's
    // left edge is at the larger x (east is on that viewer's left). The back's viewer
    // looks north, with east on their right.
    let part = sign_panel(&hoarding(0.0), 0.0).unwrap();
    assert!(x_at(&part, [0.0, 0.0, -1.0], 0.0) > x_at(&part, [0.0, 0.0, -1.0], 1.0));
    assert!(x_at(&part, [0.0, 0.0, 1.0], 0.0) < x_at(&part, [0.0, 0.0, 1.0], 1.0));
}
