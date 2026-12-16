//! Unit tests for the parent module.
use super::*;
use crate::ground::SurfaceKind;
use crate::ground::test_support::rectangle;

/// A height that rises to the east, so the solved ground is not trivially level.
fn slope(x: f64, _: f64) -> f64 {
    x * 0.05
}

/// A gravel rectangle with the sloping heights.
fn area(id: &str, rect: (f64, f64, f64, f64), layer: u32) -> AreaOutline {
    rectangle(id, rect, layer, SurfaceKind::Gravel, &slope)
}

/// Three areas: two that overlap, and one far away.
fn three() -> Vec<AreaOutline> {
    vec![
        area("a1", (0.0, 0.0, 20.0, 10.0), 0),
        area("far", (200.0, 0.0, 220.0, 10.0), 0),
        area("a2", (15.0, 5.0, 30.0, 15.0), 1),
    ]
}

#[test]
fn boxes_meet_when_they_overlap_or_touch() {
    assert!(boxes_meet((0.0, 0.0, 1.0, 1.0), (0.5, 0.5, 2.0, 2.0)));
    assert!(boxes_meet((0.0, 0.0, 1.0, 1.0), (1.0, 0.0, 2.0, 1.0)));
    assert!(!boxes_meet((0.0, 0.0, 1.0, 1.0), (1.5, 0.0, 2.0, 1.0)));
    assert!(!boxes_meet((0.0, 0.0, 1.0, 1.0), (0.0, 1.5, 1.0, 2.0)));
}

#[test]
fn a_plan_box_holds_the_outline_with_a_merge_margin() {
    let (x0, y0, x1, y1) = plan_box(&area("a", (1.0, 2.0, 3.0, 5.0), 0));
    assert!((x0 - (1.0 - MERGE_M)).abs() < 1e-12 && (y0 - (2.0 - MERGE_M)).abs() < 1e-12);
    assert!((x1 - (3.0 + MERGE_M)).abs() < 1e-12 && (y1 - (5.0 + MERGE_M)).abs() < 1e-12);
}

#[test]
fn root_follows_and_shortens_paths() {
    let mut parent = vec![0, 0, 1, 2];
    assert_eq!(root(&mut parent, 3), 0);
    assert_eq!(parent, vec![0, 0, 0, 0]);
}

#[test]
fn overlapping_areas_share_a_cluster_and_far_ones_do_not() {
    assert_eq!(clusters(&three()), vec![vec![0, 2], vec![1]]);
    assert!(clusters(&[]).is_empty());
    // Areas joined only through a third are one cluster too.
    let chain = vec![
        area("a", (0.0, 0.0, 10.0, 10.0), 0),
        area("c", (20.0, 0.0, 30.0, 10.0), 0),
        area("b", (9.0, 0.0, 21.0, 10.0), 0),
    ];
    assert_eq!(clusters(&chain), vec![vec![0, 1, 2]]);
    let groups = cluster_outlines(&three());
    let ids: Vec<Vec<&str>> = groups
        .iter()
        .map(|g| g.iter().map(|o| o.id.as_str()).collect())
        .collect();
    assert_eq!(ids, vec![vec!["a1", "a2"], vec!["far"]]);
}

#[test]
fn solving_clusters_apart_gives_the_ground_of_one_solve() {
    // The same vertices at the same heights (to the solver's tolerance) and the same
    // triangles' surfaces, whether the areas are solved together or cluster by cluster.
    let outlines = three();
    let mut whole = triangulate(&outlines, FILL_SPACING_M).unwrap();
    solve_heights(&mut whole);
    let parts = ground_mesh(&outlines).unwrap();
    assert_eq!(parts.vertices.len(), whole.vertices.len());
    assert_eq!(parts.triangles.len(), whole.triangles.len());
    let key = |v: &GroundVertex| ((v.x * 1e6).round() as i64, (v.y * 1e6).round() as i64);
    let heights: std::collections::HashMap<_, f64> = whole
        .vertices
        .iter()
        .map(|v| (key(v), v.height_m))
        .collect();
    for v in &parts.vertices {
        assert!((heights[&key(v)] - v.height_m).abs() < 1e-6);
    }
    let count = |m: &GroundMesh, s| m.surfaces.iter().filter(|&&k| k == s).count();
    assert_eq!(
        count(&parts, SurfaceKind::Gravel),
        count(&whole, SurfaceKind::Gravel)
    );
}

#[test]
fn solve_clusters_keeps_the_order_on_one_thread_or_many() {
    let groups = cluster_outlines(&three());
    let slices: Vec<&[AreaOutline]> = groups.iter().map(Vec::as_slice).collect();
    let solved = solve_clusters(&slices);
    let one = cluster_ground(&groups[1]).unwrap();
    assert_eq!(solved.len(), 2);
    assert_eq!(solved[1].as_ref().unwrap(), &one);
    // A single cluster is solved on this thread.
    assert_eq!(solve_clusters(&slices[1..]), vec![Ok(one)]);
    assert!(solve_clusters(&[]).is_empty());
}

#[test]
fn a_cluster_that_cannot_be_triangulated_fails_the_whole_ground() {
    let mut bad = area("bad", (0.0, 0.0, 10.0, 10.0), 0);
    bad.outer[1].x = f64::NAN;
    assert!(cluster_ground(std::slice::from_ref(&bad)).is_err());
    assert!(ground_mesh(&[area("ok", (50.0, 0.0, 60.0, 10.0), 0), bad]).is_err());
}

#[test]
fn joined_renumbers_each_parts_triangles() {
    let a = cluster_ground(&[area("a", (0.0, 0.0, 10.0, 10.0), 0)]).unwrap();
    let b = cluster_ground(&[area("b", (50.0, 0.0, 60.0, 10.0), 0)]).unwrap();
    let whole = GroundMesh::joined([&a, &b]);
    assert_eq!(whole.vertices.len(), a.vertices.len() + b.vertices.len());
    assert_eq!(whole.fixed.len(), whole.vertices.len());
    assert_eq!(whole.surfaces.len(), whole.triangles.len());
    let base = a.vertices.len();
    assert_eq!(
        whole.triangles[a.triangles.len()],
        b.triangles[0].map(|i| i + base)
    );
    assert_eq!(GroundMesh::joined([]), GroundMesh::default());
}

/// A square road ring `side` metres wide with its corner at `(x, y)`, at height `h`.
fn road(x: f64, y: f64, side: f64, h: f64) -> Vec<GroundVertex> {
    [(x, y), (x + side, y), (x + side, y + side), (x, y + side)]
        .into_iter()
        .map(|(x, y)| GroundVertex { x, y, height_m: h })
        .collect()
}

#[test]
fn ground_around_a_road_leaves_the_road_out() {
    let outlines = vec![area("a", (0.0, 0.0, 40.0, 20.0), 0)];
    let whole = ground_mesh(&outlines).unwrap();
    let cut = ground_mesh_around(&outlines, &[road(15.0, 5.0, 10.0, 0.5)]).unwrap();
    // Fewer triangles (the road's square is gone) and the road's corner is a vertex.
    assert!(cut.triangles.len() < whole.triangles.len());
    assert!(
        cut.vertices
            .iter()
            .any(|v| (v.x, v.y) == (15.0, 5.0) && (v.height_m - 0.5).abs() < 1e-9)
    );
}

#[test]
fn a_road_no_area_reaches_is_ignored() {
    let outlines = three();
    let whole = ground_mesh(&outlines).unwrap();
    let apart = ground_mesh_around(&outlines, &[road(500.0, 500.0, 10.0, 0.0)]).unwrap();
    assert_eq!(apart, whole);
}
