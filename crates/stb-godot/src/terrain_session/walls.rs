//! Walls in the 3D preview (T-022): the export's wall meshes, standing on the ground
//! the preview shows (the natural ground fitted to the road), so what you see matches
//! the export's collision ground closely.

use stb_core::kn5::MAX_MESH_VERTICES;
use stb_core::math::Vec3;
use stb_core::pit::{Bridge, Tunnel, beam_meshes, road_beams};
use stb_core::scene::WallBuild;
use stb_core::scenery::custom::{CustomAsset, place};
use stb_core::scenery::library::Lod;
use stb_core::scenery::{Structure, StructureKind, road_heights, structure_beams_lod};
use stb_core::wall::{WallLook, detail_meshes, split_wall, wall_meshes};

use super::{MeshArrays, TerrainSession};

/// Material index the preview's wall meshes carry; each wall kind is drawn with one
/// material of its own, so the index only has to be the same on every mesh.
const WALL_MATERIAL: i32 = 0;

/// One wall part's mesh arrays, to draw with that look's wall material.
#[derive(Debug, Clone, PartialEq)]
pub struct WallArrays {
    /// How the part looks, which picks its material.
    pub kind: WallLook,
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

    /// Sets which variant of a library model the preview draws (T-252): the detailed one
    /// seen up close, or the cheap one seen from far away. Items with no model ignore it.
    pub fn set_structure_lod(&mut self, lod: Lod) {
        self.structure_lod = lod;
    }

    /// Sets the meshes custom items draw (T-276); like the structures they change no ground.
    pub fn set_assets(&mut self, assets: Vec<CustomAsset>) {
        self.assets = assets;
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
                kind: WallLook::Concrete,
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
        self.structures
            .iter()
            .filter_map(|s: &Structure| {
                // A structure on the road also sees the road's layers, deck over road.
                let layers = |x: f64, z: f64| self.layers_at(ground.sample(x, z), s.on_road, x, z);
                Some((s, s.base_height(&layers)?))
            })
            .flat_map(|(s, base_m)| self.item_arrays(s, base_m))
            .collect()
    }

    /// The arrays `s` is drawn with, its base at `base_m`: a custom item's own triangles
    /// (their shape only; the export carries the textures), else its boxes.
    fn item_arrays(&self, s: &Structure, base_m: f64) -> Vec<WallArrays> {
        let wall = |arrays| WallArrays {
            kind: WallLook::Concrete,
            arrays,
        };
        if s.kind == StructureKind::Custom {
            let asset = self.assets.iter().find(|a| Some(&a.id) == s.asset.as_ref());
            return asset
                .map(|a| place(&a.mesh, s, base_m))
                .unwrap_or_default()
                .iter()
                .map(|part| wall(MeshArrays::from_placed(part)))
                .collect();
        }
        // A library model follows the preview's detail level; a plain item has one.
        let lod = if s.model.is_some() {
            self.structure_lod
        } else {
            Lod::High
        };
        structure_beams_lod(s, base_m, lod)
            .iter()
            .flat_map(|beam| beam_meshes(beam, WALL_MATERIAL, MAX_MESH_VERTICES))
            .map(|mesh| wall(MeshArrays::from_mesh(&mesh)))
            .collect()
    }

    /// The heights of every surface over (`x`, `z`), lowest first: the shown ground at
    /// `ground_m` and, with `with_road`, the road's and the pit lane's surfaces over it
    /// (bridge decks included), as the export's collision probe finds them.
    fn layers_at(&self, ground_m: f64, with_road: bool, x: f64, z: f64) -> Vec<f64> {
        let mut layers = vec![ground_m];
        if with_road {
            layers.extend(road_heights(&self.frames, self.closed, x, z));
            if let Some(pit) = &self.pit {
                layers.extend(road_heights(pit.lane.frames(), false, x, z));
            }
            layers.sort_by(f64::total_cmp);
        }
        layers
    }

    /// The walls the user placed, standing on the shown ground.
    fn standing_wall_arrays(&self) -> Vec<WallArrays> {
        self.walls
            .iter()
            .flat_map(|wall| {
                // Stand on the shown ground; fall back to the point's own height.
                let ground = |p: Vec3| self.shown.as_ref().map_or(p.y, |g| g.sample(p.x, p.z));
                // A layered metal barrier is several parts, each with its own look.
                split_wall(wall.kind, wall.layers, wall.ad, &wall.sections)
                    .into_iter()
                    .flat_map(|part| {
                        // Rails, tyre stacks and standoffs are drawn as their real shape,
                        // as the export writes them (T-291); the rest are boxes.
                        detail_meshes(
                            part.look,
                            &part.sections,
                            wall.height_m,
                            &ground,
                            WALL_MATERIAL,
                            MAX_MESH_VERTICES,
                        )
                        .unwrap_or_else(|| {
                            wall_meshes(
                                part.look,
                                &part.sections,
                                wall.height_m,
                                &ground,
                                WALL_MATERIAL,
                                MAX_MESH_VERTICES,
                            )
                        })
                        .iter()
                        .map(|mesh| WallArrays {
                            kind: part.look,
                            arrays: MeshArrays::from_mesh(mesh),
                        })
                        .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}

#[cfg(test)]
mod custom_tests;
#[cfg(test)]
mod layer_tests;
#[cfg(test)]
mod lod_tests;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod deck_tests;
