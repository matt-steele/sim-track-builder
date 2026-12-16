//! Unit tests for the parent module.
use super::*;

/// A vertex at `(x, y)` with height `h`.
fn v(x: f64, y: f64, h: f64) -> GroundVertex {
    GroundVertex { x, y, height_m: h }
}

/// A square ring from `(x0, y0)` with side `side`, every corner at height `h`.
fn square(x0: f64, y0: f64, side: f64, h: f64) -> Vec<GroundVertex> {
    vec![
        v(x0, y0, h),
        v(x0 + side, y0, h),
        v(x0 + side, y0 + side, h),
        v(x0, y0 + side, h),
    ]
}

/// A segment from `a` to `b` on `ring` with no splits yet.
fn seg(a: GroundVertex, b: GroundVertex, ring: usize) -> Segment {
    Segment {
        a,
        b,
        ring,
        splits: Vec::new(),
    }
}

/// Whether the interiors of two graph edges cross.
fn edges_cross(graph: &PlanarGraph, one: [usize; 2], other: [usize; 2]) -> bool {
    let first = seg(graph.nodes[one[0]], graph.nodes[one[1]], 0);
    let second = seg(graph.nodes[other[0]], graph.nodes[other[1]], 0);
    crossing(&first, &second).is_some()
}

#[test]
fn lerp_mixes_position_and_height() {
    let m = lerp(v(0.0, 0.0, 1.0), v(4.0, 2.0, 3.0), 0.25);
    assert_eq!(m, v(1.0, 0.5, 1.5));
}

#[test]
fn cross_is_the_signed_area() {
    assert_eq!(cross((1.0, 0.0), (0.0, 1.0)), 1.0);
    assert_eq!(cross((0.0, 1.0), (1.0, 0.0)), -1.0);
}

#[test]
fn on_segment_finds_interior_points_only() {
    let (a, b) = (v(0.0, 0.0, 0.0), v(10.0, 0.0, 0.0));
    assert_eq!(on_segment((2.5, 0.0), a, b), Some(0.25));
    assert_eq!(on_segment((2.5, MERGE_M / 2.0), a, b), Some(0.25));
    // Off the line, at an end, or past it.
    assert_eq!(on_segment((2.5, 0.1), a, b), None);
    assert_eq!(on_segment((0.0, 0.0), a, b), None);
    assert_eq!(on_segment((11.0, 0.0), a, b), None);
    // A zero-length edge holds nothing.
    assert_eq!(on_segment((0.0, 0.0), a, a), None);
}

#[test]
fn crossing_finds_proper_crossings_only() {
    let s = seg(v(0.0, 0.0, 0.0), v(4.0, 0.0, 0.0), 0);
    let o = seg(v(1.0, -1.0, 0.0), v(1.0, 3.0, 0.0), 1);
    assert_eq!(crossing(&s, &o), Some((0.25, 0.25)));
    // Parallel, touching at an end, and apart.
    let parallel = seg(v(0.0, 1.0, 0.0), v(4.0, 1.0, 0.0), 1);
    let touching = seg(v(4.0, 0.0, 0.0), v(4.0, 3.0, 0.0), 1);
    let apart = seg(v(9.0, -1.0, 0.0), v(9.0, 1.0, 0.0), 1);
    assert_eq!(crossing(&s, &parallel), None);
    assert_eq!(crossing(&s, &touching), None);
    assert_eq!(crossing(&s, &apart), None);
}

#[test]
fn meet_splits_both_edges_with_the_later_rings_height() {
    let mut segments = vec![
        seg(v(0.0, 0.0, 0.0), v(4.0, 0.0, 0.0), 0),
        seg(v(1.0, -1.0, 2.0), v(1.0, 3.0, 6.0), 1),
    ];
    meet(&mut segments, 0, 1);
    let shared = v(1.0, 0.0, 3.0);
    assert_eq!(segments[0].splits, vec![(0.25, shared)]);
    assert_eq!(segments[1].splits, vec![(0.25, shared)]);
    // In the other order the later ring is still the one whose height wins.
    let mut swapped = vec![segments[1].clone(), segments[0].clone()];
    for s in &mut swapped {
        s.splits.clear();
    }
    meet(&mut swapped, 0, 1);
    assert_eq!(swapped[0].splits[0].1, shared);
}

#[test]
fn meet_splits_an_edge_where_another_ends_on_it() {
    let mut segments = vec![
        seg(v(0.0, 0.0, 0.0), v(4.0, 0.0, 0.0), 0),
        seg(v(2.0, 0.0, 1.0), v(2.0, 3.0, 1.0), 1),
        seg(v(1.0, 0.0, 0.0), v(3.0, 0.0, 0.0), 2),
    ];
    // A T-junction: only the through edge is split.
    meet(&mut segments, 0, 1);
    assert_eq!(segments[0].splits, vec![(0.5, v(2.0, 0.0, 1.0))]);
    assert!(segments[1].splits.is_empty());
    // An overlap along the same line: the longer edge takes the shorter one's ends.
    meet(&mut segments, 0, 2);
    assert_eq!(segments[0].splits.len(), 3);
    // And the reverse direction: an edge whose ends lie on the other's interior.
    meet(&mut segments, 2, 0);
    assert_eq!(segments[0].splits.len(), 5);
}

#[test]
fn segments_of_closes_rings_and_drops_zero_length_edges() {
    let mut ring = square(0.0, 0.0, 2.0, 0.0);
    ring.insert(1, ring[0]);
    let segments = segments_of(&[ring], true);
    assert_eq!(segments.len(), 4);
    assert_eq!(segments[3].b, v(0.0, 0.0, 0.0));
}

#[test]
fn find_meetings_only_compares_edges_that_overlap() {
    let mut segments = segments_of(
        &[square(0.0, 0.0, 4.0, 0.0), square(2.0, 2.0, 4.0, 1.0)],
        true,
    );
    find_meetings(&mut segments);
    let splits: usize = segments.iter().map(|s| s.splits.len()).sum();
    // Two crossings, each splitting two edges.
    assert_eq!(splits, 4);
    let mut far = segments_of(
        &[square(0.0, 0.0, 1.0, 0.0), square(9.0, 9.0, 1.0, 0.0)],
        true,
    );
    find_meetings(&mut far);
    assert!(far.iter().all(|s| s.splits.is_empty()));
}

#[test]
fn node_index_merges_near_points() {
    let mut index = NodeIndex::default();
    let a = index.index(v(1.0, 1.0, 0.0));
    let b = index.index(v(1.0 + MERGE_M / 2.0, 1.0, 5.0));
    let c = index.index(v(1.0 + MERGE_M * 3.0, 1.0, 0.0));
    assert_eq!(a, b);
    assert_ne!(a, c);
    // The first vertex's height stays.
    assert_eq!(index.graph.nodes[a].height_m, 0.0);
    assert_eq!(NodeIndex::cell((MERGE_M * 2.5, -MERGE_M / 2.0)), (2, -1));
}

#[test]
fn two_overlapping_squares_become_a_planar_graph() {
    let graph = planar_graph(&[square(0.0, 0.0, 4.0, 0.0), square(2.0, 2.0, 4.0, 1.0)]);
    // 8 corners plus 2 crossings; each square's 4 edges, 2 of them split in two.
    assert_eq!(graph.nodes.len(), 10);
    assert_eq!(graph.edges.len(), 12);
    for (k, &e) in graph.edges.iter().enumerate() {
        for &f in &graph.edges[k + 1..] {
            assert!(!edges_cross(&graph, e, f), "{e:?} crosses {f:?}");
        }
    }
    // The crossings take the later (higher) square's height.
    let crossings: Vec<_> = graph.nodes[8..].to_vec();
    assert!(crossings.iter().all(|n| n.height_m == 1.0));
}

#[test]
fn shared_edges_appear_once() {
    // Two squares side by side share the edge x = 2.
    let graph = planar_graph(&[square(0.0, 0.0, 2.0, 0.0), square(2.0, 0.0, 2.0, 0.0)]);
    assert_eq!(graph.nodes.len(), 6);
    assert_eq!(graph.edges.len(), 7);
}

#[test]
fn open_chains_are_not_closed() {
    // A three-vertex chain has two edges; a ring of them has three.
    let chain = vec![v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(1.0, 1.0, 0.0)];
    assert_eq!(segments_of(std::slice::from_ref(&chain), false).len(), 2);
    assert_eq!(segments_of(&[chain], true).len(), 3);
    assert!(segments_of(&[Vec::new()], false).is_empty());
}

#[test]
fn planar_chains_split_crossings_and_let_the_later_chain_win() {
    // A level chain crossed by a rising one: they share a vertex with the later height,
    // and the chains' own end vertices are kept.
    let level = vec![v(0.0, 10.0, 1.0), v(20.0, 10.0, 1.0)];
    let rising = vec![v(10.0, 0.0, 0.0), v(10.0, 20.0, 10.0)];
    let graph = planar_chains(&[level, rising]);
    assert_eq!(graph.nodes.len(), 5);
    assert_eq!(graph.edges.len(), 4);
    let middle = graph
        .nodes
        .iter()
        .find(|n| n.plan() == (10.0, 10.0))
        .unwrap();
    assert!((middle.height_m - 5.0).abs() < 1e-9);
}

#[test]
fn planar_chains_give_a_shared_vertex_the_later_height() {
    // Two chains meeting at one end: the later chain's height is the vertex's.
    let first = vec![v(0.0, 0.0, 1.0), v(5.0, 0.0, 1.0)];
    let second = vec![v(5.0, 0.0, 7.0), v(5.0, 5.0, 7.0)];
    let graph = planar_chains(&[first, second]);
    assert_eq!(graph.nodes.len(), 3);
    assert_eq!(graph.nodes[1].height_m, 7.0);
    // Rings keep the first height, as before.
    let ring = planar_graph(&[
        vec![v(0.0, 0.0, 1.0), v(5.0, 0.0, 1.0), v(5.0, 5.0, 1.0)],
        vec![v(5.0, 0.0, 7.0), v(9.0, 0.0, 7.0), v(9.0, 3.0, 7.0)],
    ]);
    assert_eq!(ring.nodes[1].height_m, 1.0);
}

#[test]
fn nearly_parallel_chains_make_no_crossing_edges() {
    // The shape behind T-239: one chain runs 0.4 mm beside a longer one.
    let long = vec![v(0.0, 0.0, 0.0), v(30.0, 0.0, 0.0)];
    let piece = vec![v(10.0, 0.0004, 0.0), v(11.0, 0.0004, 0.0)];
    let graph = planar_chains(&[long, piece]);
    for (i, a) in graph.edges.iter().enumerate() {
        for b in &graph.edges[i + 1..] {
            assert!(!edges_cross(&graph, *a, *b));
        }
    }
}
