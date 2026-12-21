//! Ground terrain around the track, owned by the core (ENV-1, MESH-4, VIZ-7).
//!
//! The terrain is a regular [`Heightfield`] grid. Brushes ([`brush`]) raise and
//! lower it, [`conform_to_road`] makes it meet the road, [`raycast`] finds where
//! the mouse points, and [`terrain_meshes`] cuts it into [`crate::kn5::Mesh`]
//! tiles under the vertex limit. The 3D preview draws those same tiles, so once
//! the export writes them too (MESH-4), the viewport shows exactly what is exported.
//!
//! This module is the T-054 spike's prototype: it replaces `Terrain3D`, whose
//! clipmap renderer would draw a different surface from the one we export.
//! See `claude_log/archive/DECISIONS.md`.

mod blend;
pub mod brush;
mod conform;
mod fill;
mod grid;
mod mesh;
pub mod overpass;
mod raycast;
pub mod shape;

use std::fmt;

pub use blend::{
    BlendAccumulator, BlendSpec, DEFAULT_BLEND_M, DEFAULT_MAX_BLEND_M, DEFAULT_MAX_SLOPE,
    DEFAULT_SHOULDER_M, MAX_BLEND_LIMIT_M,
};
pub use brush::{Brush, Falloff};
pub use conform::{ConformSpec, RoadSample, conform_to_road, conform_to_roads};
pub use fill::{DEFAULT_GAP_FILL_M, SeamHit, facing};
pub use grid::{GridSpec, Heightfield};
pub use mesh::{TerrainMeshSpec, TileId, terrain_meshes, tile_counts, tile_mesh, tiles_near};
pub use overpass::{
    MAX_SPAN_REACH_M, OVERPASS_CLEARANCE_M, Overpasses, SPAN_SHOULDER_M, SPAN_SLOPE,
    TUNNEL_MARGIN_M, TunnelSpec,
};
pub use raycast::{MAX_RAY_STEPS, raycast};
pub use shape::{DEFAULT_FALLOFF_M, DEFAULT_HOLD_M, MAX_SHAPE_M, SeamShape, ShapeProfile};

/// Fewest grid nodes along a side: one cell.
pub const MIN_NODES_PER_SIDE: usize = 2;
/// Most grid nodes along a side. At 1 m spacing that is a 4 km square, and it
/// keeps a whole grid's heights under 64 MiB of `f32`.
pub const MAX_NODES_PER_SIDE: usize = 4097;

/// Why a terrain operation could not be done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerrainError {
    /// The grid spacing is zero, negative or not finite.
    BadSpacing,
    /// A side has fewer than [`MIN_NODES_PER_SIDE`] or more than [`MAX_NODES_PER_SIDE`] nodes.
    BadSize,
    /// The grid origin is not finite.
    BadOrigin,
    /// A height or brush value is not finite, or a radius is not positive.
    BadValue,
    /// The mesh tile size does not fit the vertex limit.
    BadTile,
    /// The UV tile size is zero, negative or not finite.
    BadUvTile,
    /// A tile index is outside the grid.
    NoSuchTile,
}

impl fmt::Display for TerrainError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        let text = match self {
            Self::BadSpacing => "terrain grid spacing must be positive".to_string(),
            Self::BadSize => format!(
                "terrain grid sides must have {MIN_NODES_PER_SIDE} to {MAX_NODES_PER_SIDE} nodes"
            ),
            Self::BadOrigin => "terrain grid origin must be finite".to_string(),
            Self::BadValue => "terrain heights and brush sizes must be finite".to_string(),
            Self::BadTile => "terrain mesh tiles must fit the vertex limit".to_string(),
            Self::BadUvTile => "terrain UV tile size must be positive".to_string(),
            Self::NoSuchTile => "terrain tile is outside the grid".to_string(),
        };
        f.write_str(&text)
    }
}

impl std::error::Error for TerrainError {}

/// Hermite smoothstep on `t` clamped to 0..1: eases in and out with zero slope at both ends.
#[must_use]
pub fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests;
