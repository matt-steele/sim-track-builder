//! The 3D preview's terrain: ground round the track that meets the road. Plain Rust
//! with no Godot types, so it is unit tested; `terrain_api.rs` only converts types.
//!
//! The ground shown is always the *natural* ground conformed to the current road, so
//! moving the road never loses the ground's shape and the ground never covers the road.
//! The natural ground is built from the document's terrain points, curves, relief and
//! imported ground (see `land`); the preview holds no edit of its own (T-181).

mod arrays;
mod background;
mod grid;
mod ground;
mod kerb_chains;
mod land;
mod others;
mod pit;
mod road;
mod trees;
mod walls;

use crate::session::describe_error;
use grid::{bounds, covers};
use stb_core::editor::LapSpan;
use stb_core::kerb::KerbBands;
use stb_core::scene::{PitScene, WallBuild, land_plan};
use stb_core::terrain::{
    ConformSpec, GridSpec, Heightfield, RoadSample, SeamShape, TerrainMeshSpec, TileId,
    tile_counts, tile_mesh,
};
use stb_core::track::Frame;

pub use arrays::{MeshArrays, kerb_arrays, road_arrays};
pub use background::{ConformJob, ConformQueue, Conformed};
pub use kerb_chains::kerb_chains;
pub use others::{pit_chains, seam_chains};
pub use pit::PaintArrays;
pub use trees::{TRANSFORM_FLOATS, tree_card_arrays, tree_transform};
pub use walls::WallArrays;

/// Grid spacing of the preview terrain, metres. Coarse enough to rebuild while dragging.
pub const GRID_SPACING_M: f64 = 4.0;
/// Ground kept round the track's bounding box, metres.
pub const MARGIN_M: f64 = 200.0;
/// Farthest the mouse ray looks for the ground, metres.
pub const MAX_RAY_M: f64 = 20_000.0;
/// How far the preview ground sits under the road, metres: deeper than the
/// core's default so the road stays on top at a distance in the viewport.
pub const PREVIEW_SINK_M: f64 = 0.25;
/// Material index the preview tiles carry (the preview has one ground material).
const GROUND_MATERIAL: i32 = 0;

/// The preview terrain.
#[derive(Debug, Clone)]
pub struct TerrainSession {
    /// The sculpted ground, before it is fitted to the road. `None` until a road is set.
    natural: Option<Heightfield>,
    /// The ground as shown: `natural` conformed to `road`.
    shown: Option<Heightfield>,
    /// The road's centre line, for conforming.
    road: Vec<RoadSample>,
    /// The other roads the export's land also meets (T-182): the pit lane's stretches on the
    /// ground and the drivable areas' outer edges, as chains for conforming.
    others: Vec<Vec<RoadSample>>,
    /// Whether `others` changed since the ground was last fitted, so the next
    /// [`TerrainSession::set_road`] fits again even for the same road.
    others_stale: bool,
    /// The 3D road it came from, for drawing, and whether it is a closed circuit.
    frames: Vec<Frame>,
    /// The hold and falloff beside each frame when the road was fitted to the terrain
    /// (T-228); empty for the plain falloff.
    shapes: Vec<Option<SeamShape>>,
    /// Whether the road closes into a circuit.
    closed: bool,
    /// How the ground is cut into meshes.
    tiling: TerrainMeshSpec,
    /// How the ground meets the road.
    conform: ConformSpec,
    /// What the natural ground is built from: terrain points, curves, relief and
    /// imported ground (ground model, L 3/4; T-042; T-058).
    sources: land::LandInputs,
    /// The kerbs on the road (T-020), measured from the layout's start like `frames`.
    kerbs: KerbBands,
    /// Where the exported lap starts and its length (T-175), so the road's atlas matches the export's.
    lap: Option<LapSpan>,
    /// The walls beside the road (T-022), at the road edge's height.
    walls: Vec<WallBuild>,
    /// The trees round the track (T-043), each with its guessed base height.
    trees: Vec<stb_core::scenery::Tree>,
    /// The simple structures placed anywhere (T-047), drawn as concrete boxes.
    structures: Vec<stb_core::scenery::Structure>,
    /// Which variant of a library model the preview draws (T-252).
    structure_lod: stb_core::scenery::library::Lod,
    /// The meshes custom items draw (T-276), drawn in the shape the export has them.
    assets: Vec<stb_core::scenery::custom::CustomAsset>,
    /// The pit lane's road (T-132), as the export builds it.
    pit: Option<PitScene>,
    /// Whether the white edge line is drawn along the road (T-231).
    edge_lines: bool,
    /// The bridge built where the road passes over itself (T-220).
    road_bridge: stb_core::pit::Bridge,
    /// The tunnel built under the road's bridge decks (T-192).
    road_tunnel: stb_core::pit::Tunnel,
    /// Fitting the ground to the road on a worker thread (T-183); see `background`.
    background: background::Background,
}

impl Default for TerrainSession {
    /// An empty session: no ground until [`TerrainSession::set_road`].
    fn default() -> Self {
        Self {
            natural: None,
            shown: None,
            road: Vec::new(),
            others: Vec::new(),
            others_stale: false,
            frames: Vec::new(),
            shapes: Vec::new(),
            closed: false,
            tiling: TerrainMeshSpec::new(GROUND_MATERIAL),
            conform: land::preview_conform(),
            sources: land::LandInputs::default(),
            kerbs: KerbBands::default(),
            lap: None,
            walls: Vec::new(),
            trees: Vec::new(),
            structures: Vec::new(),
            structure_lod: stb_core::scenery::library::Lod::High,
            assets: Vec::new(),
            pit: None,
            edge_lines: stb_core::editor::EDGE_LINES_DEFAULT,
            road_bridge: stb_core::pit::Bridge::default(),
            road_tunnel: stb_core::pit::Tunnel::default(),
            background: background::Background::default(),
        }
    }
}

impl TerrainSession {
    /// Sets the road from its 3D frames (raised onto the elevation surface; see
    /// `Editor::road_frames`). Keeps the sculpted ground if the road still fits on
    /// it; otherwise starts a new, level grid round the road. Returns the indexes of
    /// the tiles whose ground changed, so a live edit redraws only those (every tile
    /// on a new grid).
    ///
    /// # Errors
    /// A message when there are no frames or the grid would be too large.
    pub fn set_road(&mut self, frames: &[Frame], closed: bool) -> Result<Vec<usize>, String> {
        self.set_road_shaped(frames, closed, &[])
    }

    /// [`Self::set_road`] with `shapes`, the hold and falloff beside each frame (T-228):
    /// one per frame, or none for the plain falloff. A change of shapes alone refits the ground.
    ///
    /// # Errors
    /// As [`Self::set_road`].
    pub fn set_road_shaped(
        &mut self,
        frames: &[Frame],
        closed: bool,
        shapes: &[Option<SeamShape>],
    ) -> Result<Vec<usize>, String> {
        // Centre samples follow the frames, closing the loop if asked.
        if frames.is_empty() {
            return Err("the road has no samples".into());
        }
        // The same road as last time: the shown ground already fits it, since every
        // change to the natural ground refits it at once. Fitting again would be the
        // costliest step of a redraw for nothing (T-162).
        let same = self.closed == closed
            && self.frames == frames
            && self.shapes == shapes
            && !self.others_stale
            && !self.background.failed;
        if self.shown.is_some() && same {
            return Ok(Vec::new());
        }
        let mut road: Vec<RoadSample> = frames
            .iter()
            .enumerate()
            .map(|(i, f)| RoadSample::from_frame(f).with_shape(shapes.get(i).copied().flatten()))
            .collect();
        if closed && road.len() > 1 {
            road.push(road[0]);
        }
        let (lo, hi) = bounds(&road);
        let fits = self
            .natural
            .as_ref()
            .is_some_and(|n| covers(n.spec(), lo, hi));
        let before = if fits { self.shown.clone() } else { None };
        if !fits {
            let spec =
                GridSpec::around(lo, hi, MARGIN_M, GRID_SPACING_M).map_err(describe_error)?;
            self.natural = Some(Heightfield::flat(spec, 0.0).map_err(describe_error)?);
            self.apply_land();
        }
        (self.road, self.frames, self.closed) = (road, frames.to_vec(), closed);
        self.shapes = shapes.to_vec();
        self.reconform();
        Ok(self.changed_tiles(before.as_ref()))
    }

    /// Sets the kerbs drawn beside the road (T-020). They change no ground themselves:
    /// the ground meets their outer edges through [`kerb_chains`], given to
    /// [`TerrainSession::set_other_roads`] before the road. Redraw the kerbs.
    pub fn set_kerbs(&mut self, kerbs: KerbBands) {
        self.kerbs = kerbs;
    }

    /// Tiles along X and Z; (0, 0) before a road is set.
    #[must_use]
    pub fn tile_counts(&self) -> (usize, usize) {
        self.shown
            .as_ref()
            .map_or((0, 0), |hf| tile_counts(hf, &self.tiling))
    }

    /// The mesh arrays of tile `index` (row by row), in Godot's winding.
    ///
    /// # Errors
    /// A message before a road is set or for an index past the last tile.
    pub fn tile_arrays(&self, index: usize) -> Result<MeshArrays, String> {
        let hf = self.shown.as_ref().ok_or("no terrain yet")?;
        let (cols, _) = self.tile_counts();
        let id = TileId {
            col: index % cols,
            row: index / cols,
        };
        let mesh = tile_mesh(hf, &self.tiling, id).map_err(describe_error)?;
        // The preview ground draws as the export's land, under the land's square (T-165).
        let mut arrays = MeshArrays::from_mesh(&mesh);
        arrays.apply_plan(&land_plan(&self.frames));
        Ok(arrays)
    }

    /// The road's centre samples, for drawing the road strip.
    #[must_use]
    pub fn road(&self) -> &[RoadSample] {
        &self.road
    }
}

#[cfg(test)]
mod shape_tests;
#[cfg(test)]
mod tests;
