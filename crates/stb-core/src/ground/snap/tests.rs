//! Unit tests for the parent module.
use super::*;

/// A vertex at `(x, y)` with height `h`.
fn v(x: f64, y: f64, h: f64) -> GroundVertex {
    GroundVertex { x, y, height_m: h }
}

/// A long edge along y = 0 at height 1, as a two-vertex "ring" (its edge back is the same line).
fn road() -> Vec<GroundVertex> {
    vec![v(0.0, 0.0, 1.0), v(10.0, 0.0, 2.0)]
}

#[test]
fn cell_of_floors_to_the_grid() {
    assert_eq!(cell_of(0.5, 3.9), (0, 0));
    assert_eq!(cell_of(-0.1, CELL_M), (-1, 1));
}

#[test]
fn edge_grid_lists_an_edge_in_every_cell_its_grown_box_touches() {
    let grid = edge_grid(&[road()]);
    // The edge runs over three cells along x, and its growth (twice the longest reach) reaches the row below.
    assert!(grid[&(0, 0)].contains(&(0, 0)));
    assert!(grid[&(2, -1)].contains(&(0, 0)));
    assert!(!grid.contains_key(&(4, 0)));
}

#[test]
fn nearest_on_edge_projects_and_mixes_the_height() {
    let (at, d) = nearest_on_edge(v(5.0, 0.1, 9.0), v(0.0, 0.0, 1.0), v(10.0, 0.0, 2.0));
    assert_eq!((at.x, at.y, at.height_m), (5.0, 0.0, 1.5));
    assert!((d - 0.1).abs() < 1e-12);
}

#[test]
fn nearest_on_edge_clamps_to_the_ends_and_copes_with_a_point_edge() {
    let (at, d) = nearest_on_edge(v(-3.0, 4.0, 0.0), v(0.0, 0.0, 1.0), v(10.0, 0.0, 2.0));
    assert_eq!((at.x, at.y, at.height_m, d), (0.0, 0.0, 1.0, 5.0));
    let (at, _) = nearest_on_edge(v(1.0, 1.0, 0.0), v(2.0, 2.0, 7.0), v(2.0, 2.0, 7.0));
    assert_eq!((at.x, at.y, at.height_m), (2.0, 2.0, 7.0));
}

#[test]
fn snapped_finds_only_later_rings_within_reach() {
    let rings = vec![vec![v(5.0, 0.2, 0.0), v(6.0, 5.0, 0.0)], road()];
    let grid = edge_grid(&rings);
    // Ring 0 is pulled onto ring 1's edge; ring 1 would not be pulled onto ring 0.
    let at = snapped(rings[0][0], 0, &rings, &grid).expect("within reach");
    assert_eq!((at.x, at.y, at.height_m), (5.0, 0.0, 1.5));
    assert!(snapped(rings[1][0], 1, &rings, &grid).is_none());
    // Too far, or already on the edge, stays.
    assert!(snapped(v(5.0, SNAP_M + 0.01, 1.5), 0, &rings, &grid).is_none());
    assert!(snapped(v(5.0, 0.0, 0.0), 0, &rings, &grid).is_none());
}

#[test]
fn snap_rings_moves_only_the_movable_vertices_of_earlier_rings() {
    let mut rings = vec![
        vec![v(0.0, 0.0, 3.0), v(5.0, 0.2, 3.0), v(9.0, 0.1, 3.0)],
        road(),
    ];
    // Vertex 1 may move; vertex 2 is near the road but is an anchor or seam vertex.
    snap_rings(&mut rings, &[1..2, 0..0]);
    assert_eq!(rings[0][1], v(5.0, 0.0, 1.5));
    assert_eq!(rings[0][2], v(9.0, 0.1, 3.0));
    assert_eq!(rings[1], road());
}

#[test]
fn snap_rings_settles_a_chain_of_three_from_the_last_up() {
    // Ring 1 snaps onto ring 2 first; ring 0 then snaps onto ring 1's new place.
    let top = vec![v(0.0, 0.0, 1.0), v(10.0, 0.0, 1.0)];
    let mut rings = vec![
        vec![v(0.0, 3.0, 9.0), v(5.0, 0.2, 9.0)],
        vec![v(0.0, 3.0, 1.0), v(5.0, 0.2, 5.0)],
        top,
    ];
    snap_rings(&mut rings, &[1..2, 1..2, 0..0]);
    assert_eq!(rings[1][1], v(5.0, 0.0, 1.0));
    // Ring 0's vertex lies within reach of the moved ring 1 and takes its low height.
    assert!(rings[0][1].height_m < 2.0);
}

#[test]
fn snap_rings_of_one_ring_or_none_changes_nothing() {
    let mut one = vec![road()];
    snap_rings(&mut one, std::slice::from_ref(&(0..2)));
    assert_eq!(one, vec![road()]);
    snap_rings(&mut [], &[]);
}

#[test]
fn reach_grows_with_the_step_in_height_between_the_limits() {
    // A level or small step keeps the base reach; a big one earns more, up to the cap.
    assert!((reach_for(0.0) - SNAP_M).abs() < 1e-12);
    assert!((reach_for(1.0) - 1.0 / MAX_STRIP_SLOPE).abs() < 1e-12);
    assert!((reach_for(-1.0) - reach_for(1.0)).abs() < 1e-12);
    assert!((reach_for(50.0) - SNAP_MAX_M).abs() < 1e-12);
}

#[test]
fn a_vertex_a_step_above_an_edge_snaps_from_further_off() {
    // 0.4 m off is beyond the base reach, but a 1.4 m step makes a strip that steep.
    let rings = vec![vec![v(5.0, 0.4, 2.9), v(6.0, 5.0, 2.9)], road()];
    let grid = edge_grid(&rings);
    assert!(snapped(rings[0][0], 0, &rings, &grid).is_some());
    // The same distance with no step stays put.
    assert!(snapped(v(5.0, 0.4, 1.5), 0, &rings, &grid).is_none());
}
