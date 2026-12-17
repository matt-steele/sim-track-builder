//! The 3D preview's terrain (T-054 spike): ground round the track that meets the
//! road, and one height handle that raises or lowers it. Plain Rust with no Godot
//! types, so it is unit tested; `terrain_api.rs` only converts types.
//!
//! Edits are non-destructive: brushes change the *natural* ground, and the ground
//! shown is always the natural ground conformed to the current road. So moving the
//! road never loses sculpting, and sculpting never covers the road. The natural ground
//! starts from the document's terrain points, curves, relief and imported ground (see
//! `land`); a change to them rebuilds it, which also clears any unsaved brush sculpting.

mod arrays;
mod background;
mod grid;
mod ground;
mod land;
mod pit;
mod road;
mod trees;
mod walls;

use stb_core::handle::{AxisDrag, DragConstraint, Ray};

use crate::session::describe_error;
use grid::{bounds, covers};
use stb_core::editor::LapSpan;
use stb_core::kerb::KerbBands;
use stb_core::math::{UP, Vec3};
use stb_core::scene::{PitScene, WallBuild, land_plan};
use stb_core::terrain::{
    Brush, ConformSpec, Falloff, GridSpec, Heightfield, RoadSample, SeamShape, TerrainMeshSpec,
    TileId, brush, raycast, tile_counts, tile_mesh, tiles_near,
};
use stb_core::track::Frame;

pub use arrays::{MeshArrays, kerb_arrays, road_arrays};
pub use background::{ConformJob, ConformQueue, Conformed};
pub use pit::PaintArrays;
pub use trees::{TRANSFORM_FLOATS, tree_card_arrays, tree_transform};
pub use walls::WallArrays;

/// Grid spacing of the preview terrain, metres. Coarse enough to rebuild while dragging.
pub const GRID_SPACING_M: f64 = 4.0;
/// Ground kept round the track's bounding box, metres.
pub const MARGIN_M: f64 = 200.0;
/// Radius of the height handle's brush, metres.
pub const BRUSH_RADIUS_M: f64 = 40.0;
/// Farthest the mouse ray looks for the ground, metres.
pub const MAX_RAY_M: f64 = 20_000.0;
/// How far the preview ground sits under the road, metres: deeper than the
/// core's default so the road stays on top at a distance in the viewport.
pub const PREVIEW_SINK_M: f64 = 0.25;
/// Material index the preview tiles carry (the preview has one ground material).
const GROUND_MATERIAL: i32 = 0;

/// What a click in the 3D view did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    /// The click hit neither the handle nor the ground.
    Nothing,
    /// The click hit the ground, and the handle moved there.
    Moved,
    /// The click grabbed the handle; mouse moves now drag it.
    Grabbed,
}

/// A height drag in progress.
#[derive(Debug, Clone, Copy)]
struct HeightDrag {
    /// Turns mouse rays into metres moved up or down.
    constraint: AxisDrag,
    /// The natural height of the handle's node when the drag began, metres.
    start_m: f64,
}

/// The preview terrain and its handle.
#[derive(Debug, Clone)]
pub struct TerrainSession {
    /// The sculpted ground, before it is fitted to the road. `None` until a road is set.
    natural: Option<Heightfield>,
    /// The ground as shown: `natural` conformed to `road`.
    shown: Option<Heightfield>,
    /// The road's centre line, for conforming.
    road: Vec<RoadSample>,
    /// The 3D road it came from, for drawing, and whether it is a closed circuit.
    frames: Vec<Frame>,
    /// The hold and falloff beside each frame when the road was fitted to the terrain
    /// (T-228); empty for the plain falloff.
    shapes: Vec<Option<SeamShape>>,
    /// Whether the road closes into a circuit.
    closed: bool,
    /// How the ground is cut into meshes.
    tiling: TerrainMeshSpec,
    /// The handle's brush.
    brush: Brush,
    /// How the ground meets the road.
    conform: ConformSpec,
    /// The grid node the handle sits on.
    handle: Option<(usize, usize)>,
    /// The drag in progress, if any.
    drag: Option<HeightDrag>,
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
            frames: Vec::new(),
            shapes: Vec::new(),
            closed: false,
            tiling: TerrainMeshSpec::new(GROUND_MATERIAL),
            brush: Brush {
                radius_m: BRUSH_RADIUS_M,
                falloff: Falloff::Smooth,
            },
            conform: land::preview_conform(),
            handle: None,
            drag: None,
            sources: land::LandInputs::default(),
            kerbs: KerbBands::default(),
            lap: None,
            walls: Vec::new(),
            trees: Vec::new(),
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
            && !self.background.failed;
        if self.shown.is_some() && same {
            self.drag = None;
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
            self.handle = None;
        }
        (self.road, self.frames, self.closed) = (road, frames.to_vec(), closed);
        self.shapes = shapes.to_vec();
        self.drag = None;
        self.reconform();
        Ok(self.changed_tiles(before.as_ref()))
    }

    /// Sets the kerbs drawn beside the road (T-020). They lie within the ground's level
    /// shoulder and change no ground, so no tiles need redrawing; redraw the kerbs.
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

    /// The handle's position on the shown ground, if it has been placed.
    #[must_use]
    pub fn handle_position(&self) -> Option<Vec3> {
        let (hf, (col, row)) = (self.shown.as_ref()?, self.handle?);
        Some(hf.node_position(col, row))
    }

    /// Handles a click: grabs the handle if `ray` passes within `grab_radius_m`
    /// of its knob (`knob_height_m` above the ground point), else moves the
    /// handle to the ground under the ray. The UI sizes the knob for the camera.
    pub fn pick(&mut self, ray: &Ray, knob_height_m: f64, grab_radius_m: f64) -> Pick {
        // The handle wins over the ground behind it.
        if self.grab(ray, knob_height_m, grab_radius_m) {
            Pick::Grabbed
        } else if self.place(ray) {
            Pick::Moved
        } else {
            Pick::Nothing
        }
    }

    /// Starts a height drag if `ray` passes within `grab_radius_m` of the knob
    /// (`knob_height_m` above the handle's ground point); returns whether it did.
    /// A ray straight down the handle's axis cannot drive a drag, so it does not grab.
    pub fn grab(&mut self, ray: &Ray, knob_height_m: f64, grab_radius_m: f64) -> bool {
        let Some(at) = self.handle_position() else {
            return false;
        };
        let knob = at + UP * knob_height_m;
        let constraint = match ray.hit_sphere(knob, grab_radius_m) {
            Some(_) => AxisDrag::begin(knob, UP, ray),
            None => None,
        };
        let Some(constraint) = constraint else {
            return false;
        };
        let natural = self.natural.as_ref().map_or(0.0, |n| n.sample(at.x, at.z));
        self.drag = Some(HeightDrag {
            constraint,
            start_m: natural,
        });
        true
    }

    /// Moves the handle to the ground node under `ray`; false when the ray misses the ground.
    pub fn place(&mut self, ray: &Ray) -> bool {
        let Some(hf) = self.shown.as_ref() else {
            return false;
        };
        let Some(hit) = raycast(hf, ray, MAX_RAY_M) else {
            return false;
        };
        self.handle = Some(hf.nearest_node(hit.x, hit.z));
        true
    }

    /// Drags the grabbed handle to follow `ray`. Returns the indexes of the
    /// tiles that changed (to rebuild), empty when nothing is being dragged.
    pub fn drag_to(&mut self, ray: &Ray) -> Vec<usize> {
        // Move the natural ground under the handle, then refit and list the touched tiles.
        let (Some(drag), Some(node), Some(natural)) =
            (self.drag, self.handle, self.natural.as_mut())
        else {
            return Vec::new();
        };
        let Some(moved) = drag.constraint.update(ray) else {
            return Vec::new();
        };
        if brush::raise_to(natural, node, drag.start_m + moved, &self.brush).is_err() {
            return Vec::new();
        }
        let centre = natural.node_position(node.0, node.1);
        if let Some(every) = self.reconform_now() {
            return every;
        }
        let (cols, _) = self.tile_counts();
        let Some(hf) = self.shown.as_ref() else {
            return Vec::new();
        };
        tiles_near(hf, &self.tiling, centre.x, centre.z, self.brush.radius_m)
            .unwrap_or_default()
            .into_iter()
            .map(|id| id.row * cols + id.col)
            .collect()
    }

    /// Ends a drag; returns whether one was in progress.
    pub fn end_drag(&mut self) -> bool {
        self.drag.take().is_some()
    }
}

#[cfg(test)]
mod shape_tests;
#[cfg(test)]
mod tests;
