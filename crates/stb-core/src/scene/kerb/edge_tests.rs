//! Unit tests for the parent module: where a kerb's edges sit against the road and
//! the ground beyond it.
use super::tests::{LIMIT, bands, meshes, oval, span};
use super::*;
use crate::kerb::{KerbProfile, MAX_HEIGHT_M};
use crate::mesh::{RibbonSpec, ribbon_meshes};

#[test]
fn a_kerb_starts_on_the_road_edge_and_the_profile_rises_outward() {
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
    // The full-width road's vertices, built the way the scene builds them.
    let road = |f: &Frame| (-f.half_width_right, f.half_width_left);
    let spec = RibbonSpec {
        lateral_range: &road,
        uv: &crate::mesh::TEST_TILED,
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
            // The inner edge is on the road ribbon's edge: flush, no seam.
            if v.uv[0] == 0.0 {
                assert!(road_points.contains(&v.position), "{:?}", v.position);
            }
            // Nothing of a kerb lies over the road: every vertex is at or past its edge.
            let (x, z) = (f64::from(v.position[0]), f64::from(v.position[2]));
            let (s_here, off) = nearest(&line, x, z);
            let f = line.sample_at(s_here);
            let edge = if off > 0.0 {
                f.half_width_left
            } else {
                f.half_width_right
            };
            assert!(off.abs() >= edge - 1e-3, "{off} inside {edge}");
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
fn the_inner_edge_is_the_road_edge_and_the_outer_edge_is_the_ground_s_start() {
    let line = oval();
    let kerbs = bands(
        &line,
        vec![span(Side::Left, 50.0, 40.0, KerbProfile::Rounded)],
    );
    let frame = line.sample_at(70.0);
    let cross = cross(&kerbs, Side::Left, &frame);
    let inner = vertex(&frame, Side::Left, cross.as_ref(), 0.0, 0.0);
    assert_eq!(
        inner.position,
        frame.ground_point(frame.half_width_left).to_f32()
    );
    let outer = vertex(&frame, Side::Left, cross.as_ref(), 1.0, 0.0);
    let ground = outer_edges(&kerbs, &frame).1;
    assert_eq!(outer.position, frame.ground_point(ground).to_f32());
    // A right kerb runs out to negative laterals.
    let right = bands(
        &line,
        vec![span(Side::Right, 50.0, 40.0, KerbProfile::Ramp)],
    );
    let r_cross = cross_of(&right, Side::Right, &frame);
    let r_outer = vertex(&frame, Side::Right, r_cross.as_ref(), 1.0, 0.0);
    let r_ground = outer_edges(&right, &frame).0;
    assert_eq!(r_outer.position, frame.ground_point(r_ground).to_f32());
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

/// The kerb on `side` at `frame` (the module's `cross`, under another name where a
/// test shadows it).
fn cross_of(kerbs: &KerbBands, side: Side, frame: &Frame) -> Option<KerbCross> {
    cross(kerbs, side, frame)
}

/// The lap distance and signed lateral offset (positive left) of world point
/// (`x`, `z`) nearest `line`, searched over its frames.
fn nearest(line: &Centreline, x: f64, z: f64) -> (f64, f64) {
    let f = line
        .frames()
        .iter()
        .min_by(|a, b| {
            let da = (a.position.x - x).hypot(a.position.z - z);
            let db = (b.position.x - x).hypot(b.position.z - z);
            da.total_cmp(&db)
        })
        .expect("frames");
    let off = (x - f.position.x) * f.side.x + (z - f.position.z) * f.side.z;
    (f.distance, off)
}
