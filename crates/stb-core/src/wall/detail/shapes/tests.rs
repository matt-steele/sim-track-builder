//! Unit tests for the parent module.
use super::super::frame::frames;
use super::*;
use crate::wall::WallSection;

/// Two frames one metre apart on the level, the wall 0.5 m across.
fn pair() -> Vec<Frame> {
    let sections = [0.0, 1.0].map(|x| WallSection {
        near: Vec3::new(x, 0.0, 0.0),
        far: Vec3::new(x, 0.0, 0.5),
        along_m: x,
    });
    frames(&sections, 1.0, &|_| 0.0)
}

/// Plain texture positions.
fn flat(along_m: f64, point: (f64, f64)) -> (f64, f64) {
    (along_m, point.1)
}

#[test]
fn a_swept_face_is_a_quad_per_segment_facing_the_road() {
    let f = pair();
    // Down the road-facing face: faces the road (-z).
    let piece = sweep(&f[0], &f[1], &[(0.0, 0.0), (0.0, 1.0)], &flat);
    assert_eq!((piece.vertices.len(), piece.indices.len()), (4, 6));
    assert!((piece.vertices[0].normal[2] + 1.0).abs() < 1e-5);
    // A foot-length segment still has a normal.
    let foot = sweep(&f[0], &f[1], &[(0.0, 0.0), (0.0, f64::INFINITY)], &flat);
    assert!((foot.vertices[0].normal[2] + 1.0).abs() < 1e-5);
}

#[test]
fn a_solid_has_five_faces() {
    let f = pair();
    let piece = solid(&f[0], &f[1], (0.1, 0.3), (0.0, 0.5), &flat);
    assert_eq!((piece.vertices.len(), piece.indices.len()), (20, 30));
    // No normal points down: there is no underside.
    assert!(piece.vertices.iter().all(|v| v.normal[1] >= 0.0));
}
