//! Unit tests for the parent module.
use super::*;
use stb_core::kerb::{KerbBands, KerbProfile, KerbSpan};
use stb_core::kn5::Vertex;
use stb_core::math::Vec3;
use stb_core::mesh::TiledUv;
use stb_core::pit::Side;
use stb_core::scene::ROAD_STRIPS;

/// A one-piece layout: the image repeats every 10 m along and across.
const TILED: TiledUv = TiledUv {
    along_m: 10.0,
    across_m: 10.0,
};

/// The Y component of a triangle's face normal for the given index order.
fn face_y(p: &[[f32; 3]], tri: &[i32]) -> f32 {
    let at = |i: i32| p[i as usize];
    let (p0, p1, p2) = (at(tri[0]), at(tri[1]), at(tri[2]));
    let (e1, e2) = (
        [p1[0] - p0[0], p1[2] - p0[2]],
        [p2[0] - p0[0], p2[2] - p0[2]],
    );
    e1[1] * e2[0] - e1[0] * e2[1]
}

/// A straight level road east along z = 0, 10 m wide, with `n` frames 5 m apart.
fn road(n: usize) -> Vec<Frame> {
    (0..n)
        .map(|i| {
            let x = i as f64 * 5.0;
            Frame::flat(
                Vec3::new(x, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                x,
                5.0,
                5.0,
            )
        })
        .collect()
}

/// A level vertex at (x, 0, z) with UV (x, z).
fn vertex(x: f32, z: f32) -> Vertex {
    Vertex {
        position: [x, 0.0, z],
        normal: [0.0, 1.0, 0.0],
        uv: [x, z],
        tangent: [1.0, 0.0, 0.0],
    }
}

/// A one-triangle mesh in kn5 (up-facing) order.
fn triangle() -> Mesh {
    Mesh {
        cast_shadows: false,
        visible: true,
        transparent: false,
        vertices: vec![vertex(0.0, 0.0), vertex(1.0, 0.0), vertex(0.0, 1.0)],
        indices: vec![0, 2, 1],
        material: 0,
        layer: 0,
        lod_in: 0.0,
        lod_out: 0.0,
        bounds_center: [0.0; 3],
        bounds_radius: 1.0,
        renderable: true,
    }
}

#[test]
fn from_mesh_copies_vertices_and_reverses_winding() {
    // The up-facing triangle (0, 2, 1) comes out as (0, 1, 2).
    let a = MeshArrays::from_mesh(&triangle());
    assert_eq!(a.positions[2], [0.0, 0.0, 1.0]);
    assert_eq!(a.normals[0], [0.0, 1.0, 0.0]);
    assert_eq!(a.uvs[1], [1.0, 0.0]);
    assert_eq!(a.indices, vec![0, 1, 2]);
    // The kn5 order faced up; the Godot order is its mirror.
    assert!(face_y(&a.positions, &[0, 2, 1]) > 0.0);
    assert!(face_y(&a.positions, &a.indices) < 0.0);
}

#[test]
fn road_strip_spans_edge_to_edge_in_godot_winding() {
    // Three frames of ROAD_STRIPS + 1 columns; two segments of ROAD_STRIPS quads each.
    let cols = ROAD_STRIPS + 1;
    let a = road_arrays(&road(3), false, &TILED);
    assert_eq!(a.positions.len(), 3 * cols);
    assert_eq!(a.indices.len(), 2 * ROAD_STRIPS * 6);
    // Driving east, left is north (-Z): each row runs from z = -5 to z = 5.
    assert_eq!(a.positions[0], [0.0, 0.0, -5.0]);
    assert_eq!(a.positions[cols - 1], [0.0, 0.0, 5.0]);
    assert!(a.indices.chunks(3).all(|t| face_y(&a.positions, t) < 0.0));
    // V runs along the road (frame 2 is 10 m along, one repeat); U runs across it
    // from the low (right) edge, so the row's first, left vertex is one repeat across.
    assert_eq!(a.uvs[2 * cols], [1.0, 1.0]);
    assert_eq!(a.uvs[3 * cols - 1], [0.0, 1.0]);
    assert!(a.normals.iter().all(|n| *n == [0.0, 1.0, 0.0]));
}

#[test]
fn a_closed_strip_joins_its_last_row_to_its_first() {
    // Closing adds one more segment of quads, wrapping to row 0.
    let a = road_arrays(&road(3), true, &TILED);
    assert_eq!(a.indices.len(), 3 * ROAD_STRIPS * 6);
    assert!(a.indices.contains(&0) && a.indices.iter().all(|&i| (i as usize) < a.positions.len()));
}

#[test]
fn a_banked_frame_tilts_the_strip_and_its_normals() {
    // A 10% cross slope raises the left edge 0.5 m and tilts the normal towards the right.
    let banked: Vec<Frame> = road(2)
        .into_iter()
        .map(|f| f.with_cross_slope(0.1))
        .collect();
    let a = road_arrays(&banked, false, &TILED);
    assert!((a.positions[0][1] - 0.5).abs() < 1e-5);
    assert!((a.positions[ROAD_STRIPS][1] + 0.5).abs() < 1e-5);
    assert!(a.normals[0][1] < 1.0 && a.normals[0][2] > 0.0);
}

#[test]
fn road_strip_needs_two_samples() {
    // No segment to draw from zero or one frame.
    assert_eq!(road_arrays(&[], false, &TILED), MeshArrays::default());
    assert_eq!(road_arrays(&road(1), true, &TILED), MeshArrays::default());
}

#[test]
fn strip_indices_join_rows_strip_by_strip() {
    // Two rows of two columns: one quad, two up-facing triangles; closed adds the way back.
    assert_eq!(strip_indices(2, 2, false), vec![1, 2, 0, 1, 3, 2]);
    assert_eq!(strip_indices(2, 2, true).len(), 12);
}

#[test]
fn godot_winding_drops_a_partial_triangle() {
    // A trailing index that does not complete a triangle is ignored.
    assert_eq!(godot_winding([0, 1, 2, 3].into_iter()), vec![0, 2, 1]);
}

/// The default oval's frames, a closed lap, and its length.
fn lap() -> (Vec<Frame>, f64) {
    use stb_core::track::{CentrelineSource, OvalSpec};
    let line = OvalSpec::default().centreline().unwrap();
    (line.frames().to_vec(), line.length())
}

/// One 1.2 m wide, 10 cm high rounded kerb on `side` from 100 m for 40 m, on a lap
/// `lap_m` long that is closed or not.
fn one_kerb(side: Side, lap_m: f64, closed: bool) -> KerbBands {
    KerbBands {
        spans: vec![KerbSpan {
            side,
            start_s: 100.0,
            length_m: 40.0,
            width_m: 1.2,
            height_m: 0.1,
            shape: KerbProfile::Rounded.shape(),
        }],
        lap_m,
        closed,
    }
}

#[test]
fn the_road_keeps_its_full_width_beside_a_kerb() {
    // In the middle of a left kerb the road's left column is still the road edge,
    // and the kerb's inner column is that same point.
    let (frames, lap_m) = lap();
    let kerbs = one_kerb(Side::Left, lap_m, true);
    let cols = road_strips(&frames) + 1;
    let a = road_arrays(&frames, true, &TILED);
    let row = frames
        .iter()
        .position(|f| (f.distance - 120.0).abs() < 1.0)
        .unwrap();
    let f = &frames[row];
    let expected = f.ground_point(f.half_width_left).to_f32();
    assert_eq!(a.positions[row * cols], expected);
    let kerb = kerb_arrays(&frames, &kerbs);
    assert!(kerb.iter().any(|m| m.positions.contains(&expected)));
    // The right edge is untouched, and away from the kerb the left edge is too.
    let right = f.ground_point(-f.half_width_right).to_f32();
    assert_eq!(a.positions[row * cols + cols - 1], right);
    assert_eq!(
        a.positions[0],
        frames[0].ground_point(frames[0].half_width_left).to_f32()
    );
}

#[test]
fn kerbs_on_an_open_road_stop_at_its_ends() {
    // The oval's frames as an open road: a kerb over its end is cut there, not joined
    // back to the start, so every vertex stays near the road's end.
    let (frames, lap_m) = lap();
    let mut over_end = one_kerb(Side::Right, lap_m, false);
    over_end.spans[0].start_s = lap_m - 20.0;
    let arrays = kerb_arrays(&frames, &over_end);
    assert_eq!(arrays.len(), 1);
    let last = frames[frames.len() - 1].position;
    let far = arrays[0]
        .positions
        .iter()
        .map(|p| (f64::from(p[0]) - last.x).hypot(f64::from(p[2]) - last.z))
        .fold(0.0, f64::max);
    assert!(far < 30.0, "{far}");
    assert!(kerb_arrays(&frames, &KerbBands::default()).is_empty());
}

#[test]
fn kerb_arrays_are_the_export_meshes_in_godot_winding() {
    // One kerb gives one mesh: the export's kerb mesh with each triangle reversed.
    let (frames, lap_m) = lap();
    let kerbs = one_kerb(Side::Right, lap_m, true);
    let arrays = kerb_arrays(&frames, &kerbs);
    assert_eq!(arrays.len(), 1);
    let line = Centreline::new(frames.clone(), lap_m).unwrap();
    let mesh = &kerb_meshes(&line, &kerbs, KERB_MATERIAL, MAX_MESH_VERTICES)[0];
    assert_eq!(arrays[0], MeshArrays::from_mesh(mesh));
    assert!(
        arrays[0]
            .indices
            .chunks(3)
            .all(|t| face_y(&arrays[0].positions, t) <= 0.0)
    );
    // It rises above the road between its edges.
    assert!(arrays[0].positions.iter().any(|p| f64::from(p[1]) > 0.05));
    // Frames that cannot make a lap draw nothing.
    assert!(kerb_arrays(&[], &kerbs).is_empty());
}

#[test]
fn a_plan_lays_out_uvs_from_world_x_and_z() {
    // Each vertex's UV comes from its position in the square.
    let mut a = road_arrays(&road(3), false, &TILED);
    let plan = stb_core::mesh::PlanFrame {
        min_x: 0.0,
        min_z: -5.0,
        size_m: 10.0,
    };
    a.apply_plan(&plan);
    assert_eq!(a.uvs.len(), a.positions.len());
    assert_eq!(a.uvs[0], [0.0, 0.0]);
    assert_eq!(a.uvs[a.uvs.len() - 1], [1.0, 1.0]);
}

#[test]
fn the_strip_is_cut_where_the_atlas_starts_a_new_piece() {
    // A 64 m atlas holds 44 m pieces (64 - 4 m tile - 16 m overrun); 61 frames 5 m
    // apart (300 m) cross six piece breaks, so the strip has seven runs, each
    // repeating its last row as the next run's first.
    let atlas = stb_core::mesh::RoadAtlas::new(64.0, 10.0, 4.0).unwrap();
    let run = stb_core::mesh::AtlasRun {
        atlas: &atlas,
        offset_m: 0.0,
    };
    let cols = ROAD_STRIPS + 1;
    let a = road_arrays(&road(61), false, &run);
    assert_eq!(a.positions.len(), (61 + 6) * cols);
    assert_eq!(a.indices.len(), 60 * ROAD_STRIPS * 6);
    // Every UV stays inside its piece's column and the image's height.
    assert!(a.uvs.iter().all(|uv| (0.0..=1.0).contains(&uv[1])));
}

#[test]
fn push_row_adds_one_vertex_per_column() {
    // One row of `cols` vertices, across the road from left to right.
    let frames = road(1);
    let mut a = MeshArrays::default();
    push_row(&mut a, (&frames[0], 0.0), 3, (&TILED, 0));
    assert_eq!(a.positions.len(), 3);
    assert_eq!((a.normals.len(), a.uvs.len()), (3, 3));
    assert_eq!(a.uvs[1], [0.5, 0.0]);
}
