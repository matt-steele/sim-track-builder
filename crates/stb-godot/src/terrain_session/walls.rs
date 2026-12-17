//! Walls in the 3D preview (T-022): the export's wall meshes, standing on the ground
//! the preview shows (the natural ground fitted to the road), so what you see matches
//! the export's collision ground closely.

use stb_core::kn5::MAX_MESH_VERTICES;
use stb_core::math::Vec3;
use stb_core::pit::{Bridge, Tunnel, beam_meshes, road_beams};
use stb_core::scene::WallBuild;
use stb_core::scenery::{Structure, structure_beams};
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
    /// (the road edge's own height where there is no ground yet), then the pit
    /// road's bridge parts (T-220), which are concrete, then the placed structures
    /// (T-047), which are drawn in concrete too.
    #[must_use]
    pub fn wall_arrays(&self) -> Vec<WallArrays> {
        self.standing_wall_arrays()
            .into_iter()
            .chain(self.structure_arrays())
            .chain(self.placed_structure_arrays())
            .collect()
    }

    /// Sets the simple structures placed anywhere (T-047). They change no ground, so no
    /// tiles need redrawing; redraw the walls.
    pub fn set_structures(&mut self, structures: Vec<Structure>) {
        self.structures = structures;
    }

    /// Sets the bridge built where the road passes over itself (T-220) and the tunnel
    /// under its decks (T-192). They change no ground, so no tiles need redrawing; redraw
    /// the walls.
    pub fn set_road_structure(&mut self, (bridge, tunnel): (Bridge, Tunnel)) {
        (self.road_bridge, self.road_tunnel) = (bridge, tunnel);
    }

    /// The bridge parts' mesh arrays, drawn with the concrete wall material: the pit
    /// lane's, then those of the road over itself. They stand on the road itself, at
    /// the heights the export gives them.
    fn structure_arrays(&self) -> Vec<WallArrays> {
        let pit = self.pit.as_ref().map_or(&[][..], |p| &p.structure[..]);
        let road = road_beams(
            &self.frames,
            self.closed,
            (&self.road_bridge, &self.road_tunnel),
        );
        pit.iter()
            .chain(&road)
            .flat_map(|beam| beam_meshes(beam, WALL_MATERIAL, MAX_MESH_VERTICES))
            .map(|mesh| WallArrays {
                kind: WallKind::Concrete,
                arrays: MeshArrays::from_mesh(&mesh),
            })
            .collect()
    }

    /// The placed structures' boxes, standing on the shown ground as the export stands
    /// them on its own. With no ground shown yet none are drawn, and neither is one with
    /// no ground under it, as in the export.
    fn placed_structure_arrays(&self) -> Vec<WallArrays> {
        let Some(ground) = self.shown.as_ref() else {
            return Vec::new();
        };
        let lowest = |x: f64, z: f64| Some(ground.sample(x, z));
        self.structures
            .iter()
            .filter_map(|s: &Structure| Some((s, s.base_height(&lowest)?)))
            .flat_map(|(s, base_m)| structure_beams(s, base_m))
            .flat_map(|beam| beam_meshes(&beam, WALL_MATERIAL, MAX_MESH_VERTICES))
            .map(|mesh| WallArrays {
                kind: WallKind::Concrete,
                arrays: MeshArrays::from_mesh(&mesh),
            })
            .collect()
    }

    /// The walls the user placed, standing on the shown ground.
    fn standing_wall_arrays(&self) -> Vec<WallArrays> {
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
