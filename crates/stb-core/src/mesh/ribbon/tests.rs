//! Unit tests for the parent module.
use super::*;
use crate::mesh::{AtlasRun, RoadAtlas, TiledUv};
use crate::track::{CentrelineSource, OvalSpec};

/// The first exports' tiling: 10 m along, 14 m across.
const TILED: TiledUv = TiledUv {
    along_m: 10.0,
    across_m: 14.0,
};

/// The road range: edge to edge.
fn road(f: &Frame) -> (f64, f64) {
    (-f.half_width_right, f.half_width_left)
}

/// A ribbon spec over the road range with the given vertex limit.
fn spec(range: &dyn Fn(&Frame) -> (f64, f64), max_vertices: usize) -> RibbonSpec<'_> {
    RibbonSpec {
        lateral_range: range,
        uv: &TILED,
        strips: 1,
        material: 3,
        max_vertices,
    }
}

/// A small oval centreline: about 600 samples at 1 m spacing.
fn line() -> Centreline {
    let o = OvalSpec {
        straight_m: 100.0,
        radius_m: 50.0,
        width_m: 10.0,
        spacing_m: 1.0,
        ..OvalSpec::default()
    };
    o.centreline().unwrap()
}

#[test]
fn splits_into_chunks_under_the_vertex_limit() {
    // 600 quads with a 100-vertex limit means 49 quads per chunk and a short last chunk.
    let meshes = ribbon_meshes(&line(), &spec(&road, 100)).unwrap();
    assert!(meshes.len() > 10);
    assert!(meshes.iter().all(|m| m.vertices.len() <= 100));
    let quads: usize = meshes.iter().map(|m| m.indices.len() / 6).sum();
    assert_eq!(quads, line().len());
    assert!(
        meshes
            .iter()
            .all(|m| m.material == 3 && m.visible && m.renderable)
    );
}

#[test]
fn an_open_ribbon_stops_at_the_last_sample() {
    // One quad fewer than a loop, ending on the last sample rather than wrapping to the first.
    let line = line();
    let meshes = open_ribbon_meshes(&line, &spec(&road, 100)).unwrap();
    let quads: usize = meshes.iter().map(|m| m.indices.len() / 6).sum();
    assert_eq!(quads, line.len() - 1);
    let last = &meshes[meshes.len() - 1].vertices;
    let end = line.frames()[line.len() - 1].point_at(-5.0).to_f32();
    assert_eq!(last[last.len() - 2].position, end);
    assert!(open_ribbon_meshes(&line, &spec(&road, 1)).is_err());
}

#[test]
fn indices_stay_in_range() {
    // Every index points at a vertex of its own mesh.
    for m in ribbon_meshes(&line(), &spec(&road, 100)).unwrap() {
        assert!(m.indices.iter().all(|&i| usize::from(i) < m.vertices.len()));
    }
}

#[test]
fn triangles_face_up() {
    // The right-handed cross product of each triangle points the same way as the normal (up).
    for m in ribbon_meshes(&line(), &spec(&road, 100)).unwrap() {
        for t in m.indices.chunks(3) {
            let p = |i: u16| {
                let [x, y, z] = m.vertices[usize::from(i)].position;
                Vec3::new(f64::from(x), f64::from(y), f64::from(z))
            };
            let n = (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0]));
            assert!(n.y > 0.0, "downward triangle {t:?}");
        }
    }
}

#[test]
fn chunks_share_border_positions_and_close_the_loop() {
    // The first vertex pair of each chunk repeats the last pair of the one before,
    // and the final chunk ends on the very first pair, so the loop has no gaps.
    let meshes = ribbon_meshes(&line(), &spec(&road, 100)).unwrap();
    for pair in meshes.windows(2) {
        let (a, b) = (&pair[0].vertices, &pair[1].vertices);
        assert_eq!(a[a.len() - 2].position, b[0].position);
        assert_eq!(a[a.len() - 1].position, b[1].position);
    }
    let last = &meshes[meshes.len() - 1].vertices;
    let start = &meshes[0].vertices;
    for k in 0..2 {
        let (e, s) = (last[last.len() - 2 + k].position, start[k].position);
        assert!((0..3).all(|i| (e[i] - s[i]).abs() < 1e-3));
    }
}

#[test]
fn uvs_tile_along_and_across() {
    // The low edge has u = 0, the high edge u = width / tile, and v grows with distance.
    let m = &ribbon_meshes(&line(), &spec(&road, 100)).unwrap()[0];
    assert_eq!(m.vertices[0].uv, [0.0, 0.0]);
    assert!((m.vertices[1].uv[0] - 10.0 / 14.0).abs() < 1e-6);
    // The second sample is one step along the lap, so v = step / tile.
    let step = line().frames()[1].distance;
    assert!((f64::from(m.vertices[2].uv[1]) - step / 10.0).abs() < 1e-6);
    assert_eq!(m.vertices[0].normal, [0.0, 1.0, 0.0]);
}

#[test]
fn a_grass_band_sits_beside_the_road() {
    // A band from the left edge outwards lies entirely outside the road.
    let grass = |f: &Frame| (f.half_width_left, f.half_width_left + 20.0);
    let m = &ribbon_meshes(&line(), &spec(&grass, 100)).unwrap()[0];
    let f = line().frames()[0];
    let lateral = |v: &Vertex| {
        let p = Vec3::new(f64::from(v.position[0]), 0.0, f64::from(v.position[2]));
        (p - f.position).dot(f.side)
    };
    assert!((lateral(&m.vertices[0]) - 5.0).abs() < 1e-5);
    assert!((lateral(&m.vertices[1]) - 25.0).abs() < 1e-5);
}

#[test]
fn rejects_bad_inputs() {
    // Each kind of bad input gets its own error.
    let l = line();
    let tiny = Centreline::new(l.frames()[..2].to_vec(), 2.0).unwrap();
    assert_eq!(
        ribbon_meshes(&tiny, &spec(&road, 100)),
        Err(RibbonError::TooFewSamples)
    );
    assert_eq!(
        ribbon_meshes(&l, &spec(&road, 2)),
        Err(RibbonError::BadVertexLimit)
    );
    assert_eq!(
        ribbon_meshes(&l, &spec(&road, 70_000)),
        Err(RibbonError::BadVertexLimit)
    );
    let flat = |_: &Frame| (1.0, 1.0);
    assert_eq!(
        ribbon_meshes(&l, &spec(&flat, 100)),
        Err(RibbonError::BadRange(0))
    );
}

#[test]
fn a_tiled_layout_repeats_along_and_across() {
    // U runs 0 to 10/14 across the 10 m road; V is metres along over 10.
    let meshes = ribbon_meshes(&line(), &spec(&road, 100)).unwrap();
    let v = &meshes[0].vertices;
    assert!((v[1].uv[0] - 10.0 / 14.0).abs() < 1e-5);
    assert_eq!(v[0].uv[0], 0.0);
    assert!((v[2].uv[1] - line().frames()[1].distance as f32 / 10.0).abs() < 1e-5);
}

#[test]
fn a_layout_with_pieces_starts_a_mesh_at_each_break() {
    // An atlas whose pieces are about 100 m: the 600 m loop is cut at each break,
    // even though the vertex limit would allow one mesh, and every mesh's rows lie
    // in one column.
    let atlas = RoadAtlas::new(140.0, 10.0, 4.0).unwrap();
    let run = AtlasRun {
        atlas: &atlas,
        offset_m: 0.0,
    };
    let s = RibbonSpec {
        uv: &run,
        ..spec(&road, 60_000)
    };
    let line = line();
    let meshes = ribbon_meshes(&line, &s).unwrap();
    assert_eq!(meshes.len(), atlas.pieces_for(line.length()));
    let quads: usize = meshes.iter().map(|m| m.indices.len() / 6).sum();
    assert_eq!(quads, line.len());
    for m in &meshes {
        let us: Vec<f32> = m.vertices.iter().map(|v| v.uv[0]).collect();
        let span = us.iter().copied().fold(f32::MIN, f32::max)
            - us.iter().copied().fold(f32::MAX, f32::min);
        assert!(f64::from(span) * atlas.size_m <= atlas.column_m);
        assert!(m.vertices.iter().all(|v| (0.0..=1.0).contains(&v.uv[1])));
    }
}

#[test]
fn bounding_sphere_contains_every_vertex() {
    // The sphere covers each vertex, and an empty list gives a zero sphere.
    let m = &ribbon_meshes(&line(), &spec(&road, 100)).unwrap()[0];
    let (c, r) = bounding_sphere(&m.vertices);
    for v in &m.vertices {
        let d: f32 = (0..3)
            .map(|i| (v.position[i] - c[i]).powi(2))
            .sum::<f32>()
            .sqrt();
        assert!(d <= r + 1e-3);
    }
    assert_eq!(bounding_sphere(&[]), ([0.0; 3], 0.0));
}

#[test]
fn errors_describe_themselves() {
    // Each message names the problem.
    assert!(RibbonError::TooFewSamples.to_string().contains('3'));
    assert!(RibbonError::BadVertexLimit.to_string().contains("two rows"));
    assert!(RibbonError::BadStrips.to_string().contains("1 strip"));
    assert!(RibbonError::BadRange(4).to_string().contains('4'));
}

#[test]
fn several_strips_add_rows_of_vertices_across_the_road() {
    // 4 strips means 5 vertices per row, evenly spaced across the road, 2 triangles per strip.
    let mut s = spec(&road, 500);
    s.strips = 4;
    let meshes = ribbon_meshes(&line(), &s).unwrap();
    assert!(
        meshes
            .iter()
            .all(|m| m.vertices.len() <= 500 && m.vertices.len() % 5 == 0)
    );
    let quads: usize = meshes.iter().map(|m| m.indices.len() / (6 * 4)).sum();
    assert_eq!(quads, line().len());
    let first = &meshes[0];
    let lateral = |i: usize| f64::from(first.vertices[i].uv[0]) * 14.0;
    assert!((0..5).all(|i| (lateral(i) - 2.5 * i as f64).abs() < 1e-4));
    // Every triangle still faces up and every index is valid.
    for m in &meshes {
        assert!(m.indices.iter().all(|&i| usize::from(i) < m.vertices.len()));
        for t in m.indices.chunks(3) {
            let p = |i: u16| {
                let [x, y, z] = m.vertices[usize::from(i)].position;
                Vec3::new(f64::from(x), f64::from(y), f64::from(z))
            };
            assert!((p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0])).y > 0.0);
        }
    }
}

#[test]
fn strip_counts_and_limits_are_checked_together() {
    // Zero strips is an error; the limit must hold two rows of the chosen width.
    let mut s = spec(&road, 100);
    s.strips = 0;
    assert_eq!(ribbon_meshes(&line(), &s), Err(RibbonError::BadStrips));
    s.strips = 4;
    s.max_vertices = 9;
    assert_eq!(ribbon_meshes(&line(), &s), Err(RibbonError::BadVertexLimit));
    s.max_vertices = min_vertex_limit(4);
    assert!(ribbon_meshes(&line(), &s).is_ok());
    assert_eq!(min_vertex_limit(1), 4);
}
