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

#[test]
fn add_seams_splits_crossings_and_skips_empty_segments() {
    // Four vertices; the segments 0-1 and 2-3 cross, so the second is split there at the
    // height along it, and a segment from a vertex to itself is nothing.
    let node = |x: f64, y: f64, h: f64| Node {
        position: Point2::new(x, y),
        height_m: h,
        seam: true,
    };
    let nodes = vec![
        node(0.0, 0.0, 0.0),
        node(10.0, 10.0, 0.0),
        node(0.0, 10.0, 0.0),
        node(10.0, 0.0, 4.0),
    ];
    let mut cdt = Cdt::bulk_load_cdt(nodes, Vec::new()).unwrap();
    add_seams(&mut cdt, &[[0, 1], [2, 3], [1, 1]]).unwrap();
    assert_eq!(cdt.num_vertices(), 5);
    let middle = cdt
        .vertices()
        .find(|v| v.data().position == Point2::new(5.0, 5.0));
    assert!((middle.unwrap().data().height_m - 2.0).abs() < 1e-9);
}

#[test]
fn caught_turns_a_panic_into_none() {
    assert_eq!(caught(|| 3), Some(3));
    assert_eq!(caught(|| -> u8 { panic!("spade") }), None);
}

#[test]
fn height_along_mixes_by_distance_along_the_segment() {
    let node = |x: f64, h: f64| Node {
        position: Point2::new(x, 0.0),
        height_m: h,
        seam: true,
    };
    assert_eq!(
        height_along(node(0.0, 0.0), node(4.0, 4.0), Point2::new(9.0, 3.0)),
        4.0
    );
}
