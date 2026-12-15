//! Unit tests for the parent module.
use super::*;
use crate::kerb::{KerbProfile, KerbSpan, MAX_HEIGHT_M};
use crate::kn5::NodeKind;
use crate::mesh::{RibbonSpec, ribbon_meshes};
use crate::track::{CentrelineSource, OvalSpec};

/// Most vertices per test mesh.
const LIMIT: usize = 60_000;

/// The default oval.
fn oval() -> Centreline {
    OvalSpec::default().centreline().unwrap()
}

/// One kerb on `side` from `start_s` for `length_m`, 1.2 m wide and 15 cm high.
fn span(side: Side, start_s: f64, length_m: f64, profile: KerbProfile) -> KerbSpan {
    KerbSpan {
        side,
        start_s,
        length_m,
        width_m: 1.2,
        height_m: MAX_HEIGHT_M,
        profile,
    }
}

/// Bands on `line`'s lap holding `spans`.
fn bands(line: &Centreline, spans: Vec<KerbSpan>) -> KerbBands {
    KerbBands {
        spans,
        lap_m: line.length(),
        closed: true,
    }
}

/// The meshes of `nodes`.
fn meshes(nodes: &[Node]) -> Vec<&Mesh> {
    nodes
        .iter()
        .filter_map(|n| match &n.kind {
            NodeKind::Mesh(m) => Some(m.as_ref()),
            NodeKind::Dummy { .. } => None,
        })
        .collect()
}

#[test]
fn road_range_is_cut_where_there_is_a_kerb() {
    let line = oval();
    let kerbs = bands(
        &line,
        vec![span(Side::Left, 50.0, 40.0, KerbProfile::Rounded)],
    );
    let frame = line.sample_at(70.0);
    let (low, high) = road_range(&kerbs, &frame);
    assert_eq!(low, -frame.half_width_right);
    assert!((high - (frame.half_width_left - 1.2)).abs() < 1e-12);
    // Away from it, and with no kerbs, the full road.
    let far = line.sample_at(300.0);
    assert_eq!(
        road_range(&kerbs, &far),
        (-far.half_width_right, far.half_width_left)
    );
    assert_eq!(
        road_range(&KerbBands::default(), &frame).1,
        frame.half_width_left
    );
}

#[test]
fn runs_cover_each_kerb_with_a_bare_row_either_side() {
    let line = oval();
    let kerbs = bands(
        &line,
        vec![span(Side::Right, 50.0, 40.0, KerbProfile::Flat)],
    );
    let found = runs(&line, &kerbs, Side::Right);
    assert_eq!(found.len(), 1);
    let (first, last) = found[0];
    let n = line.len();
    assert!(cross(&kerbs, Side::Right, line.wrapped(first)).is_none());
    assert!(cross(&kerbs, Side::Right, line.wrapped(first + 1)).is_some());
    assert!(cross(&kerbs, Side::Right, line.wrapped(last)).is_none());
    assert!(cross(&kerbs, Side::Right, line.wrapped(last - 1)).is_some());
    assert!(last < n);
    // Nothing on the other side.
    assert!(runs(&line, &kerbs, Side::Left).is_empty());
}

#[test]
fn a_kerb_through_the_start_line_is_one_run_and_one_right_round_is_the_lap() {
    let line = oval();
    let n = line.len();
    let lap = line.length();
    let through = bands(
        &line,
        vec![span(Side::Left, lap - 20.0, 40.0, KerbProfile::Rounded)],
    );
    let found = runs(&line, &through, Side::Left);
    assert_eq!(found.len(), 1);
    assert!(found[0].0 < n && found[0].1 > n);
    let all = bands(
        &line,
        vec![span(Side::Left, 0.0, lap, KerbProfile::Rounded)],
    );
    let mut wide = all.clone();
    // Starting half a row before the line and running two laps, every row has a kerb.
    wide.spans[0].start_s = -line.wrapped(1).distance / 2.0;
    wide.spans[0].length_m = lap * 2.0;
    assert_eq!(runs(&line, &wide, Side::Left), vec![(0, n)]);
}

#[test]
fn an_open_roads_runs_stop_at_its_ends() {
    // The same kerbs on an open road: one through the start splits in two, and
    // one along the whole road runs from the first row to the last.
    let line = oval();
    let n = line.len();
    let lap = line.length();
    let mut through = bands(
        &line,
        vec![span(Side::Left, lap - 20.0, 40.0, KerbProfile::Rounded)],
    );
    through.closed = false;
    let found = runs(&line, &through, Side::Left);
    assert!(found.iter().all(|&(first, last)| first < last && last < n));
    let mut wide = through.clone();
    wide.spans[0].start_s = -1.0;
    wide.spans[0].length_m = lap * 2.0;
    assert_eq!(runs(&line, &wide, Side::Left), vec![(0, n - 1)]);
}

#[test]
fn open_runs_include_the_bare_rows_inside_the_road() {
    assert_eq!(
        open_runs(&[false, true, true, false, true]),
        vec![(0, 3), (3, 4)]
    );
    assert_eq!(open_runs(&[true, false]), vec![(0, 1)]);
    assert!(open_runs(&[false, false]).is_empty());
}

#[test]
fn pieces_share_their_border_rows() {
    assert_eq!(pieces((0, 10), 4), vec![(0, 3), (3, 6), (6, 9), (9, 10)]);
    assert_eq!(pieces((5, 7), 100), vec![(5, 7)]);
    assert_eq!(pieces((0, 2), 1), vec![(0, 1), (1, 2)]);
}

#[test]
fn kerb_edges_are_the_road_edges_and_the_profile_rises_between() {
    let line = oval();
    let kerbs = bands(
        &line,
        vec![
            span(Side::Left, 50.0, 40.0, KerbProfile::Rounded),
            span(Side::Right, 120.0, 30.0, KerbProfile::Ramp),
        ],
    );
    let mut counter = 10;
    let nodes = kerb_nodes(&line, &kerbs, 3, LIMIT, &mut counter);
    assert_eq!(nodes.len(), 2);
    assert_eq!(counter, 12);
    assert_eq!(nodes[0].name, "01KERB11");
    assert_eq!(nodes[1].name, "02KERB12");
    // The narrowed road's vertices, built the way the scene builds them.
    let road = |f: &Frame| road_range(&kerbs, f);
    let spec = RibbonSpec {
        lateral_range: &road,
        uv_along_tile_m: 10.0,
        uv_across_tile_m: 10.0,
        strips: 4,
        material: 0,
        max_vertices: LIMIT,
    };
    let road_points: Vec<[f32; 3]> = ribbon_meshes(&line, &spec)
        .unwrap()
        .iter()
        .flat_map(|m| m.vertices.iter().map(|v| v.position))
        .collect();
    let mut highest: f32 = 0.0;
    for mesh in meshes(&nodes) {
        assert_eq!(mesh.material, 3);
        for v in &mesh.vertices {
            let at_edge = v.uv[0] == 0.0 || v.uv[0] == 1.0;
            // Both edges are on the road ribbon or its original edge: flush, no seam.
            if v.uv[0] == 0.0 {
                assert!(road_points.contains(&v.position), "{:?}", v.position);
            }
            if !at_edge {
                highest = highest.max(v.position[1]);
            }
            let n = v.normal;
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            assert!((len - 1.0).abs() < 1e-4);
        }
        // No triangle repeats a position (the tapered ends' rows are left out).
        for tri in mesh.indices.chunks(3) {
            let tri = [tri[0], tri[1], tri[2]];
            assert!(!degenerate(&mesh.vertices, tri));
        }
    }
    // The flat oval's road is at 0 m, so the kerbs' tops show their height.
    assert!(
        (f64::from(highest) - MAX_HEIGHT_M).abs() < 0.01,
        "{highest}"
    );
}

#[test]
fn the_outer_edge_is_the_road_edge_point() {
    let line = oval();
    let kerbs = bands(
        &line,
        vec![span(Side::Left, 50.0, 40.0, KerbProfile::Rounded)],
    );
    let frame = line.sample_at(70.0);
    let cross = cross(&kerbs, Side::Left, &frame);
    let outer = vertex(&frame, Side::Left, cross, 1.0, 0.0);
    assert_eq!(
        outer.position,
        frame.ground_point(frame.half_width_left).to_f32()
    );
    let inner = vertex(&frame, Side::Left, cross, 0.0, 0.0);
    let cut = road_range(&kerbs, &frame).1;
    assert_eq!(inner.position, frame.ground_point(cut).to_f32());
    // A bare row's vertices all sit at the edge, with the road's normal.
    let bare = vertex(&frame, Side::Right, None, 0.3, 0.0);
    assert_eq!(
        bare.position,
        frame.ground_point(-frame.half_width_right).to_f32()
    );
    assert_eq!(
        bare.normal,
        frame.normal_at(-frame.half_width_right).to_f32()
    );
}

#[test]
fn long_runs_split_under_the_vertex_limit() {
    let line = oval();
    let lap = line.length();
    let kerbs = bands(
        &line,
        vec![span(Side::Left, 0.0, lap * 0.9, KerbProfile::Flat)],
    );
    let mut counter = 0;
    let limit = 10 * (KERB_STRIPS + 1);
    let nodes = kerb_nodes(&line, &kerbs, 3, limit, &mut counter);
    assert!(nodes.len() > 1);
    assert!(meshes(&nodes).iter().all(|m| m.vertices.len() <= limit));
}

#[test]
fn kerb_meshes_are_the_named_nodes_meshes_left_then_right() {
    // The preview's unnamed meshes match the export's nodes one for one, in order.
    let line = oval();
    let kerbs = bands(
        &line,
        vec![
            span(Side::Right, 100.0, 30.0, KerbProfile::Rounded),
            span(Side::Left, 300.0, 30.0, KerbProfile::Ramp),
        ],
    );
    let plain = kerb_meshes(&line, &kerbs, 5, LIMIT);
    let mut counter = 0;
    let nodes = kerb_nodes(&line, &kerbs, 5, LIMIT, &mut counter);
    assert_eq!(plain.len(), 2);
    assert_eq!(meshes(&nodes), plain.iter().collect::<Vec<_>>());
    // Left first: its mesh lies on the high-lateral side, round s = 300.
    let first = line.sample_at(315.0);
    let p = plain[0].vertices[0].position;
    let near = (f64::from(p[0]) - first.position.x).hypot(f64::from(p[2]) - first.position.z);
    assert!(near < 30.0, "{near}");
    assert!(plain.iter().all(|m| m.material == 5));
}

#[test]
fn no_kerbs_make_no_meshes() {
    let line = oval();
    assert!(kerb_meshes(&line, &bands(&line, Vec::new()), 0, LIMIT).is_empty());
}
