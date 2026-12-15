//! Terrain meshes: the grid cut into square tiles, each a ready-to-write
//! [`Mesh`] under the kn5 vertex limit. Tiles share their border nodes, so
//! there are no cracks, and a brush stroke only needs its own tiles rebuilt.

use std::ops::RangeInclusive;

use super::{Heightfield, TerrainError};
use crate::kn5::{MAX_MESH_VERTICES, Mesh, Vertex};
use crate::mesh::ground_mesh;

/// How terrain is cut into meshes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerrainMeshSpec {
    /// Grid cells along each side of a tile.
    pub tile_cells: usize,
    /// Metres over which the ground texture repeats once, in both directions.
    pub uv_tile_m: f64,
    /// Index of the material in the `.kn5` the meshes use.
    pub material: i32,
}

impl TerrainMeshSpec {
    /// Default cells per tile side: 64 x 64 cells is 4,225 vertices, small
    /// enough to rebuild while dragging and to cull well.
    pub const DEFAULT_TILE_CELLS: usize = 64;
    /// Default texture repeat, metres.
    pub const DEFAULT_UV_TILE_M: f64 = 8.0;

    /// The default tiling for `material`.
    #[must_use]
    pub fn new(material: i32) -> Self {
        Self {
            tile_cells: Self::DEFAULT_TILE_CELLS,
            uv_tile_m: Self::DEFAULT_UV_TILE_M,
            material,
        }
    }

    /// Checks a tile fits the kn5 vertex limit and the UV repeat is usable.
    ///
    /// # Errors
    /// [`TerrainError::BadTile`] or [`TerrainError::BadUvTile`].
    pub fn validate(&self) -> Result<(), TerrainError> {
        let side = self
            .tile_cells
            .checked_add(1)
            .ok_or(TerrainError::BadTile)?;
        if self.tile_cells == 0 || side.saturating_mul(side) > MAX_MESH_VERTICES {
            return Err(TerrainError::BadTile);
        }
        if !(self.uv_tile_m.is_finite() && self.uv_tile_m > 0.0) {
            return Err(TerrainError::BadUvTile);
        }
        Ok(())
    }
}

/// A tile's position in the tiling: column along X, row along Z.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TileId {
    /// Tile column, from the grid's X origin.
    pub col: usize,
    /// Tile row, from the grid's Z origin.
    pub row: usize,
}

/// How many tiles cover the grid along X and Z.
#[must_use]
pub fn tile_counts(hf: &Heightfield, spec: &TerrainMeshSpec) -> (usize, usize) {
    let g = hf.spec();
    (
        (g.cols - 1).div_ceil(spec.tile_cells),
        (g.rows - 1).div_ceil(spec.tile_cells),
    )
}

/// Every tile's mesh, row by row.
///
/// # Errors
/// [`TerrainError`] for a spec that does not fit the vertex limit.
pub fn terrain_meshes(hf: &Heightfield, spec: &TerrainMeshSpec) -> Result<Vec<Mesh>, TerrainError> {
    spec.validate()?;
    let (cols, rows) = tile_counts(hf, spec);
    (0..rows)
        .flat_map(|row| (0..cols).map(move |col| TileId { col, row }))
        .map(|id| tile_mesh(hf, spec, id))
        .collect()
}

/// The tiles a brush of `radius_m` at world point `x`, `z` can change, so only
/// they need rebuilding. That includes one node beyond the brush, because a
/// node's normal depends on its neighbours, and both tiles that share a border node.
///
/// # Errors
/// [`TerrainError`] for a bad spec, a point that is not finite, or a radius
/// that is negative or not finite.
pub fn tiles_near(
    hf: &Heightfield,
    spec: &TerrainMeshSpec,
    x: f64,
    z: f64,
    radius_m: f64,
) -> Result<Vec<TileId>, TerrainError> {
    // Check the inputs, then find the tile ranges along each axis.
    spec.validate()?;
    if !(radius_m.is_finite() && radius_m >= 0.0 && x.is_finite() && z.is_finite()) {
        return Err(TerrainError::BadValue);
    }
    let (cols, rows) = tile_counts(hf, spec);
    let (gc, gr) = hf.spec().to_grid(x, z);
    let r = radius_m / hf.spec().spacing_m;
    let (Some(tc), Some(tr)) = (
        tile_span(gc - r, gc + r, hf.spec().cols, spec.tile_cells, cols),
        tile_span(gr - r, gr + r, hf.spec().rows, spec.tile_cells, rows),
    ) else {
        return Ok(Vec::new());
    };
    Ok(tr
        .flat_map(|row| tc.clone().map(move |col| TileId { col, row }))
        .collect())
}

/// Along one axis: the tiles holding any node within one node of `lo`..`hi`
/// (fractional node positions), or `None` when that misses the grid's `nodes`.
fn tile_span(
    lo: f64,
    hi: f64,
    nodes: usize,
    tile_cells: usize,
    tiles: usize,
) -> Option<RangeInclusive<usize>> {
    // Widen by one node for the normals, and clamp to the grid.
    let last = (nodes - 1) as f64;
    let (lo, hi) = (lo.floor() - 1.0, hi.ceil() + 1.0);
    if hi < 0.0 || lo > last {
        return None;
    }
    let (n0, n1) = (lo.max(0.0) as usize, hi.min(last) as usize);
    // Tile t holds nodes t * cells ..= (t + 1) * cells.
    let first = n0.div_ceil(tile_cells).saturating_sub(1);
    let end = (n1 / tile_cells).min(tiles - 1);
    Some(first..=end)
}

/// One tile's mesh: triangles facing up, the same winding as the road ribbons.
///
/// # Errors
/// [`TerrainError`] for a bad spec or a tile outside the grid.
pub fn tile_mesh(
    hf: &Heightfield,
    spec: &TerrainMeshSpec,
    id: TileId,
) -> Result<Mesh, TerrainError> {
    // Find the tile's node range; edge tiles may be smaller.
    spec.validate()?;
    let (cols, rows) = tile_counts(hf, spec);
    if id.col >= cols || id.row >= rows {
        return Err(TerrainError::NoSuchTile);
    }
    let g = *hf.spec();
    let c0 = id.col * spec.tile_cells;
    let r0 = id.row * spec.tile_cells;
    let w = spec.tile_cells.min(g.cols - 1 - c0) + 1;
    let h = spec.tile_cells.min(g.rows - 1 - r0) + 1;
    // One vertex per node, row by row.
    let mut vertices = Vec::with_capacity(w * h);
    for row in r0..r0 + h {
        for col in c0..c0 + w {
            vertices.push(vertex(hf, col, row, spec.uv_tile_m));
        }
    }
    Ok(ground_mesh(vertices, cell_indices(w, h), spec.material))
}

/// Triangle indices for a `width` x `height` node patch. Per cell, with `a` at (col, row),
/// `b` one column on and `c` one row on: (a, c, b) and (b, c, d). Seen from
/// above (+Y) with X east and Z south, that is the ribbons' up-facing winding.
fn cell_indices(width: usize, height: usize) -> Vec<u16> {
    let mut indices = Vec::with_capacity((width - 1) * (height - 1) * 6);
    for row in 0..height - 1 {
        for col in 0..width - 1 {
            let a = (row * width + col) as u16;
            let (b, c, d) = (a + 1, a + width as u16, a + width as u16 + 1);
            indices.extend([a, c, b, b, c, d]);
        }
    }
    indices
}

/// The vertex for node `(col, row)`; UVs come from world position so they run
/// on across tile borders.
fn vertex(hf: &Heightfield, col: usize, row: usize, uv_tile_m: f64) -> Vertex {
    let p = hf.node_position(col, row);
    Vertex {
        position: p.to_f32(),
        normal: hf.normal(col, row).to_f32(),
        uv: [(p.x / uv_tile_m) as f32, (p.z / uv_tile_m) as f32],
        tangent: hf.tangent(col, row).to_f32(),
    }
}

#[cfg(test)]
mod tests;
