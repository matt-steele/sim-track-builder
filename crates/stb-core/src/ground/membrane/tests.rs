//! Unit tests for the parent module.
use super::*;
use crate::ground::test_support::rectangle;
use crate::ground::{FILL_SPACING_M, SurfaceKind, triangulate};

/// A vertex at `(x, y)` with height `h`.
fn v(x: f64, y: f64, h: f64) -> GroundVertex {
    GroundVertex { x, y, height_m: h }
}

/// A fan of four triangles round a free centre vertex, with the corners fixed at `heights`.
fn fan(heights: [f64; 4]) -> GroundMesh {
    let corners = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
    let mut vertices: Vec<GroundVertex> = corners
        .iter()
        .zip(heights)
        .map(|(&(x, y), h)| v(x, y, h))
        .collect();
    vertices.push(v(0.0, 0.0, 0.0));
    GroundMesh {
        vertices,
        fixed: vec![true, true, true, true, false],
        triangles: vec![[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]],
        surfaces: vec![SurfaceKind::Grass; 4],
    }
}

#[test]
fn cotangents_of_simple_angles() {
    // A right angle has cotangent 0, 45 degrees has 1, and a flat triangle counts as 0.
    assert!(cot_at(v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0)).abs() < 1e-12);
    assert!((cot_at(v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(1.0, 1.0, 0.0)) - 1.0).abs() < 1e-12);
    assert_eq!(
        cot_at(v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(2.0, 0.0, 0.0)),
        0.0
    );
}

#[test]
fn the_system_weighs_edges_and_frees_only_unfixed_vertices() {
    let system = System::new(&fan([1.0, 2.0, 3.0, 4.0]));
    assert_eq!(system.free, vec![false, false, false, false, true]);
    assert!(system.neighbours.iter().flatten().all(|e| e.1 >= 0.0));
    // The centre sees four equal spokes.
    assert_eq!(system.neighbours[4].len(), 4);
    assert!((system.diagonal[4] - 4.0 * system.neighbours[4][0].1).abs() < 1e-12);
    // A x on the centre alone, and the pull of the fixed corners.
    let mut out = vec![0.0; 5];
    system.apply(&[9.0, 9.0, 9.0, 9.0, 1.0], &mut out);
    assert_eq!(&out[..4], &[0.0; 4]);
    assert!((out[4] - system.diagonal[4]).abs() < 1e-12);
    let b = system.rhs(&[1.0, 2.0, 3.0, 4.0, 0.0]);
    assert!((b[4] - 10.0 * system.neighbours[4][0].1).abs() < 1e-12);
    assert_eq!(dot(&[1.0, 2.0], &[3.0, 4.0]), 11.0);
}

#[test]
fn a_free_vertex_settles_at_its_neighbours_balance() {
    // Equal spokes: the centre takes the mean of the corners.
    let mut mesh = fan([1.0, 2.0, 3.0, 6.0]);
    let steps = solve_heights(&mut mesh);
    assert!((mesh.vertices[4].height_m - 3.0).abs() < 1e-9);
    assert!(steps < MAX_ITERATIONS);
    assert_eq!(mesh.vertices[0].height_m, 1.0);
}

#[test]
fn an_already_solved_system_takes_no_steps() {
    let mut mesh = fan([2.0; 4]);
    let system = System::new(&mesh);
    let b = system.rhs(&[2.0; 5]);
    let mut x = vec![0.0, 0.0, 0.0, 0.0, 2.0];
    assert_eq!(conjugate_gradient(&system, &b, &mut x), 0);
    // With nothing fixed, the free vertices stay level at zero.
    mesh.fixed = vec![false; 5];
    assert_eq!(solve_heights(&mut mesh), 0);
    assert!(mesh.vertices.iter().all(|v| v.height_m == 0.0));
}

#[test]
fn heights_inside_never_overshoot_the_outline() {
    // A wavy outline: every inside height stays between its lowest and highest.
    let wave = |x: f64, y: f64| (x / 3.0).sin() * 2.0 + (y / 2.0).cos();
    let area = rectangle("a", (0.0, 0.0, 40.0, 24.0), 0, SurfaceKind::Gravel, &wave);
    let mut mesh = triangulate(&[area], FILL_SPACING_M).unwrap();
    solve_heights(&mut mesh);
    let ring: Vec<f64> = mesh
        .vertices
        .iter()
        .zip(&mesh.fixed)
        .filter(|(_, f)| **f)
        .map(|(v, _)| v.height_m)
        .collect();
    let (lo, hi) = ring
        .iter()
        .fold((f64::MAX, f64::MIN), |(a, b), h| (a.min(*h), b.max(*h)));
    assert!(
        mesh.vertices
            .iter()
            .all(|v| v.height_m >= lo - 1e-9 && v.height_m <= hi + 1e-9)
    );
}

#[test]
fn edge_weights_sum_each_edges_halves_and_clamp_negatives() {
    // Neighbour 3 seen twice (summed), 1 once, 2 with a negative total (clamped).
    let summed = edge_weights(vec![(3, 0.25), (1, 0.5), (2, -0.75), (3, 0.5), (2, 0.25)]);
    assert_eq!(summed, vec![(1, 0.5), (2, 0.0), (3, 0.75)]);
    assert!(edge_weights(Vec::new()).is_empty());
}
