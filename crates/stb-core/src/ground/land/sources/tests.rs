//! Unit tests for the parent module.
use super::*;
use crate::ground::SurfaceKind;
use crate::ground::ground_mesh;
use crate::ground::test_support::rectangle;
use crate::math::Vec3;

/// A level frame at world (`x`, 0, `z`), `distance` metres along, heading east, 5 m
/// each side.
fn frame(x: f64, z: f64, distance: f64) -> Frame {
    // Heading east (+x), the left side is north, which is world -z.
    Frame::flat(
        Vec3::new(x, 0.0, z),
        Vec3::new(1.0, 0.0, 0.0),
        distance,
        5.0,
        5.0,
    )
}

/// A straight open road `length` metres long, 10 m wide, from the origin eastwards.
fn straight(length: f64) -> Centreline {
    let frames = (0..=length as usize)
        .step_by(10)
        .map(|x| frame(x as f64, 0.0, x as f64))
        .collect();
    // An open line's last frame sits at its length, so give the lap a metre more.
    Centreline::new(frames, length + 1.0).unwrap()
}

#[test]
fn an_open_road_is_one_ring_with_its_end_columns() {
    // 11 frames each side plus 3 inner columns at each end, closed in the seam.
    let mut sources = LandSources::default();
    sources.add_open_road(&straight(100.0), 4);
    assert_eq!(sources.holes.len(), 1);
    let ring = &sources.holes[0][0];
    assert_eq!(ring.len(), 11 + 3 + 11 + 3);
    let seam = &sources.seams[0];
    assert_eq!(seam.len(), ring.len() + 1);
    assert_eq!(seam.first(), seam.last());
    // Left edge first (plan north is -z, so the left edge is at plan y = 5).
    assert_eq!(ring[0], (0.0, 5.0));
    // The end's columns run from the left edge to the right one: 2.5, 0, -2.5.
    assert_eq!(&ring[11..14], &[(100.0, 2.5), (100.0, 0.0), (100.0, -2.5)]);
    // And back across the start from right to left.
    assert_eq!(&ring[25..], &[(0.0, -2.5), (0.0, 0.0), (0.0, 2.5)]);
    // A one-strip ribbon has no inner columns.
    let frames = straight(100.0);
    assert!(across(&frames.frames()[0], 1, true).is_empty());
}

#[test]
fn a_circuit_is_two_closed_seams_and_one_even_odd_hole() {
    // A square loop of four frames.
    let frames = vec![
        frame(0.0, 0.0, 0.0),
        frame(100.0, 0.0, 100.0),
        frame(100.0, -100.0, 200.0),
        frame(0.0, -100.0, 300.0),
    ];
    let mut sources = LandSources::default();
    sources.add_circuit(
        &Centreline::new(frames, 400.0).unwrap(),
        &KerbBands::default(),
    );
    assert_eq!(sources.seams.len(), 2);
    assert!(sources.seams.iter().all(|s| s.len() == 5 && s[0] == s[4]));
    assert_eq!(sources.holes.len(), 1);
    assert_eq!(sources.holes[0].len(), 2);
}

#[test]
fn outer_edge_steps_out_by_the_kerb_width_where_there_is_one() {
    // A 1.5 m kerb on each side from 50 m for 100 m of the straight: full width at 100 m.
    let line = straight(200.0);
    let span = |side| crate::kerb::KerbSpan {
        side,
        start_s: 50.0,
        length_m: 100.0,
        width_m: 1.5,
        height_m: 0.05,
        profile: crate::kerb::KerbProfile::Rounded,
    };
    let kerbs = KerbBands {
        spans: vec![span(Side::Left), span(Side::Right)],
        lap_m: line.length(),
        closed: false,
    };
    let frames = line.frames();
    let at = frames.iter().position(|f| f.distance >= 100.0).unwrap();
    let left = outer_edge(frames, &kerbs, true);
    let right = outer_edge(frames, &kerbs, false);
    // Plan north is -z, so the left side is at plan y = half width + kerb.
    assert!((left[at].y - (frames[at].half_width_left + 1.5)).abs() < 1e-9);
    assert!((right[at].y + (frames[at].half_width_right + 1.5)).abs() < 1e-9);
    // At the start, no kerb: the road edge, as `edge` gives it.
    assert_eq!(left[0], edge(frames, true)[0]);
}

#[test]
fn areas_add_their_outside_but_not_their_road_seam() {
    // A 20 by 10 rectangle whose bottom edge is its seam along the road.
    let outline = rectangle(
        "a",
        (0.0, 0.0, 20.0, 10.0),
        0,
        SurfaceKind::Gravel,
        &|_, _| 1.0,
    );
    let mesh = ground_mesh(std::slice::from_ref(&outline)).unwrap();
    let mut sources = LandSources::default();
    sources.add_areas(&mesh, &[outline]);
    // Up 10, across 20, down 10, one metre apart; nothing along y = 0.
    assert_eq!(sources.seams.len(), 40);
    assert!(sources.seams.iter().all(|s| s.len() == 2));
    assert!(sources.seams.iter().all(|s| s[0].y > 0.0 || s[1].y > 0.0));
    assert_eq!(sources.holes.len(), 1);
}

#[test]
fn outside_edges_are_those_one_triangle_uses() {
    // Two triangles sharing a diagonal: four outside edges, the diagonal left out.
    let mesh = GroundMesh {
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        ..GroundMesh::default()
    };
    let edges = outside_edges(&mesh);
    assert_eq!(edges, vec![[0, 1], [1, 2], [2, 3], [3, 0]]);
}
