//! Walls in the 3D preview (T-022): the export's wall meshes, standing on the ground
//! the preview shows (the natural ground fitted to the road), so what you see matches
//! the export's collision ground closely.

use stb_core::kn5::MAX_MESH_VERTICES;
use stb_core::math::Vec3;
use stb_core::scene::WallBuild;
use stb_core::wall::{WallKind, wall_meshes};

use super::{MeshArrays, TerrainSession};

/// Material index the preview's wall meshes carry; each wall kind is drawn with one
/// material of its own, so the index only has to be the same on every mesh.
const WALL_MATERIAL: i32 = 0;

/// One wall kind's mesh arrays, to draw with that kind's wall material.
#[derive(Debug, Clone, PartialEq)]
pub struct WallArrays {
    /// What the wall is made of, which picks its material.
    pub kind: WallKind,
    /// The mesh to draw.
    pub arrays: MeshArrays,
}

impl TerrainSession {
    /// Sets the walls drawn beside the road (T-022), measured at the road edge's
    /// height. They change no ground, so no tiles need redrawing; redraw the walls.
    pub fn set_walls(&mut self, walls: Vec<WallBuild>) {
        self.walls = walls;
    }

    /// The walls' mesh arrays, one per mesh, each standing on the shown ground
    /// (the road edge's own height where there is no ground yet).
    #[must_use]
    pub fn wall_arrays(&self) -> Vec<WallArrays> {
        self.walls
            .iter()
            .flat_map(|wall| {
                // Stand on the shown ground; fall back to the point's own height.
                let ground = |p: Vec3| self.shown.as_ref().map_or(p.y, |g| g.sample(p.x, p.z));
                wall_meshes(
                    &wall.sections,
                    wall.height_m,
                    &ground,
                    WALL_MATERIAL,
                    MAX_MESH_VERTICES,
                )
                .iter()
                .map(|mesh| WallArrays {
                    kind: wall.kind,
                    arrays: MeshArrays::from_mesh(mesh),
                })
                .collect::<Vec<_>>()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
