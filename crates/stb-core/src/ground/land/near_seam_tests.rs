//! Unit tests for seams that nearly coincide (T-224).
use super::tests::{small, square_hole, v};
use super::*;

#[test]
fn seams_that_nearly_coincide_still_triangulate() {
    // Two seams run along one line a hair apart with different vertices (a pit taper's
    // edge beside the track's own, T-224): they merge into shared vertices, not a panic.
    let mut sources = square_hole(0.0);
    let hair = 4e-7;
    sources.seams.push(vec![
        v(0.0, hair, 0.0),
        v(1.3, hair, 0.0),
        v(2.0, -hair, 0.0),
        v(5.1, hair, 0.0),
        v(9.7, 0.0, 0.0),
    ]);
    let mesh = build_land(&sources, &Landform::new(&[]), &small()).unwrap();
    assert!(!mesh.triangles.is_empty());
}
