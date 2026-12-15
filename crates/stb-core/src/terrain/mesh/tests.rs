//! Unit tests for the parent module.
use super::*;
use crate::terrain::{Brush, Falloff, GridSpec, brush};

/// A grid of `cols` x `rows` nodes at 2 m spacing from the origin, all level at 1 m.
fn field(cols: usize, rows: usize) -> Heightfield {
    let spec = GridSpec {
        origin_x: 0.0,
        origin_z: 0.0,
        spacing_m: 2.0,
        cols,
        rows,
    };
    Heightfield::flat(spec, 1.0).unwrap()
}

/// Tiles of `cells` cells per side, 4 m UV repeat, material 2.
fn tiling(cells: usize) -> TerrainMeshSpec {
    TerrainMeshSpec {
        tile_cells: cells,
        uv_tile_m: 4.0,
        material: 2,
    }
}

/// The Y component of a triangle's face normal (positive faces up).
fn face_up(mesh: &Mesh, tri: &[u16]) -> f32 {
    let pos = |i: u16| mesh.vertices[i as usize].position;
    let (p0, p1, p2) = (pos(tri[0]), pos(tri[1]), pos(tri[2]));
    let (e1, e2) = (
        [p1[0] - p0[0], p1[2] - p0[2]],
        [p2[0] - p0[0], p2[2] - p0[2]],
    );
    // Y of (p1 - p0) x (p2 - p0) uses only the X and Z components.
    e1[1] * e2[0] - e1[0] * e2[1]
}

#[test]
fn spec_defaults_and_validation() {
    // The default fits the limit; zero, oversized tiles and a bad UV repeat do not.
    let d = TerrainMeshSpec::new(7);
    assert_eq!(d.material, 7);
    assert_eq!(d.validate(), Ok(()));
    assert_eq!(tiling(0).validate(), Err(TerrainError::BadTile));
    assert_eq!(tiling(255).validate(), Err(TerrainError::BadTile));
    assert_eq!(tiling(254).validate(), Ok(()));
    assert_eq!(tiling(usize::MAX).validate(), Err(TerrainError::BadTile));
    let bad_uv = TerrainMeshSpec {
        uv_tile_m: 0.0,
        ..tiling(4)
    };
    assert_eq!(bad_uv.validate(), Err(TerrainError::BadUvTile));
}

#[test]
fn meshes_tile_the_grid_with_shared_borders() {
    // 11 x 6 nodes (10 x 5 cells) in 4-cell tiles: 3 x 2 tiles, edge tiles smaller.
    let hf = field(11, 6);
    let meshes = terrain_meshes(&hf, &tiling(4)).unwrap();
    assert_eq!(tile_counts(&hf, &tiling(4)), (3, 2));
    assert_eq!(meshes.len(), 6);
    let counts: Vec<usize> = meshes.iter().map(|m| m.vertices.len()).collect();
    assert_eq!(counts, vec![25, 25, 15, 10, 10, 6]);
    // Every cell is drawn exactly once: 10 x 5 cells, two triangles each.
    let tris: usize = meshes.iter().map(|m| m.indices.len() / 3).sum();
    assert_eq!(tris, 100);
    // Tile (1, 0) starts on tile (0, 0)'s last column: x = 4 cells * 2 m.
    assert_eq!(meshes[1].vertices[0].position, [8.0, 1.0, 0.0]);
    assert_eq!(meshes[0].vertices[4].position, [8.0, 1.0, 0.0]);
}

#[test]
fn triangles_face_up_and_carry_the_material() {
    // Every triangle's normal points up, matching the ribbons' winding.
    let hf = field(6, 6);
    let m = tile_mesh(&hf, &tiling(5), TileId { col: 0, row: 0 }).unwrap();
    assert_eq!(m.material, 2);
    assert!(!m.cast_shadows && m.visible && m.renderable);
    assert!(m.indices.chunks(3).all(|t| face_up(&m, t) > 0.0));
    assert!(m.bounds_radius > 0.0);
}

#[test]
fn vertices_follow_the_heights() {
    // A raised node shows in position, tilts its neighbours' normals, and UVs follow world X/Z.
    let mut hf = field(9, 9);
    let b = Brush {
        radius_m: 6.0,
        falloff: Falloff::Smooth,
    };
    brush::raise(&mut hf, (4, 4), 3.0, &b).unwrap();
    let m = tile_mesh(&hf, &tiling(8), TileId { col: 0, row: 0 }).unwrap();
    let centre = &m.vertices[4 * 9 + 4];
    assert_eq!(centre.position, [8.0, 4.0, 8.0]);
    assert_eq!(centre.uv, [2.0, 2.0]);
    let side = &m.vertices[4 * 9 + 3];
    assert!(side.normal[0] < 0.0, "normal leans away from the hill");
    let n = side.normal;
    assert!((n[0] * n[0] + n[1] * n[1] + n[2] * n[2] - 1.0).abs() < 1e-5);
}

#[test]
fn tile_mesh_refuses_bad_input() {
    // Tiles outside the grid and a bad spec.
    let hf = field(11, 6);
    let outside = TileId { col: 3, row: 0 };
    assert_eq!(
        tile_mesh(&hf, &tiling(4), outside),
        Err(TerrainError::NoSuchTile)
    );
    assert_eq!(
        tile_mesh(&hf, &tiling(0), TileId { col: 0, row: 0 }),
        Err(TerrainError::BadTile)
    );
    assert_eq!(terrain_meshes(&hf, &tiling(0)), Err(TerrainError::BadTile));
}

#[test]
fn tiles_near_includes_neighbours_and_shared_borders() {
    // 41 x 41 nodes, 10-cell tiles (4 x 4 tiles), 2 m spacing.
    let hf = field(41, 41);
    let t = tiling(10);
    // Deep inside tile (1, 1) with a small brush: just that tile.
    let one = tiles_near(&hf, &t, 30.0, 30.0, 1.0).unwrap();
    assert_eq!(one, vec![TileId { col: 1, row: 1 }]);
    // On the border node shared by tiles 0 and 1 (node 10, x = 20 m): both, in X and Z.
    let border = tiles_near(&hf, &t, 20.0, 20.0, 0.0).unwrap();
    assert_eq!(border.len(), 4);
    // A brush over the far corner, and one hanging off the grid.
    let corner = tiles_near(&hf, &t, 80.0, 80.0, 3.0).unwrap();
    assert_eq!(corner, vec![TileId { col: 3, row: 3 }]);
    // Off the west edge, 9 m round z = 30 m: rows 10.5..19.5 plus a node each
    // side reach the border nodes 10 and 20, so rows 0 to 2 of column 0.
    let off = tiles_near(&hf, &t, -10.0, 30.0, 9.0).unwrap();
    let col0 = |row| TileId { col: 0, row };
    assert_eq!(off, vec![col0(0), col0(1), col0(2)]);
}

#[test]
fn tiles_near_misses_and_bad_input() {
    // Far off the grid gives nothing; bad numbers are refused.
    let hf = field(41, 41);
    let t = tiling(10);
    assert!(tiles_near(&hf, &t, -500.0, 0.0, 5.0).unwrap().is_empty());
    assert!(tiles_near(&hf, &t, 0.0, 500.0, 5.0).unwrap().is_empty());
    assert_eq!(
        tiles_near(&hf, &t, 0.0, 0.0, -1.0),
        Err(TerrainError::BadValue)
    );
    assert_eq!(
        tiles_near(&hf, &t, f64::NAN, 0.0, 1.0),
        Err(TerrainError::BadValue)
    );
    assert_eq!(
        tiles_near(&hf, &tiling(0), 0.0, 0.0, 1.0),
        Err(TerrainError::BadTile)
    );
}

#[test]
fn rebuilding_near_tiles_matches_a_full_rebuild() {
    // After a brush stroke, rebuilding only the near tiles gives the same meshes as rebuilding all.
    let mut hf = field(41, 41);
    let t = tiling(10);
    let mut meshes = terrain_meshes(&hf, &t).unwrap();
    let b = Brush {
        radius_m: 7.0,
        falloff: Falloff::Linear,
    };
    brush::raise(&mut hf, (20, 15), 5.0, &b).unwrap();
    let p = hf.node_position(20, 15);
    for id in tiles_near(&hf, &t, p.x, p.z, b.radius_m).unwrap() {
        meshes[id.row * 4 + id.col] = tile_mesh(&hf, &t, id).unwrap();
    }
    assert_eq!(meshes, terrain_meshes(&hf, &t).unwrap());
}
