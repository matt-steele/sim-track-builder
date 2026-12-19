//! Builds the whole `.kn5` for a track from its centreline.

use super::PitScene;
use super::Surface;
use super::area::GroundScene;
// Re-exported here too, where the scene modules have always found it.
use super::custom::add_custom;
use super::edge_line::scene_paint;
pub use super::error::SceneError;
use super::layout::TextureLayout;
use super::markers::{MarkerLayout, grid_pits, place_markers, place_markers_with_pits};
use super::material::DetailTiles;
use super::material::{MARKER_MATERIAL_INDEX, SceneAssets, scene_materials};
use super::open_ends::{RoadEnds, ab_gates};
use super::paint::add_paint;
use super::placed::add_placed;
use super::spawn::{SPAWN_CLEARANCE_M, ground_probe, stand_spawns};
use super::structure::add_structure;
use super::timing::timing_gates;
use super::trees::add_trees;
use super::validate::validate;
use super::wall::{WallBuild, add_walls};
use crate::grid::GridShape;
use crate::ground::GroundMesh;
use crate::kerb::KerbBands;
use crate::kn5::{Kn5, Node};
use crate::pit::PitStructure;
use crate::scenery::custom::{CustomAsset, DecorImage};
use crate::scenery::{Structure, Tree};
use crate::timing::{AUTOMATIC_SECTOR_FRACTIONS, TimingError, sector_distances};
use crate::track::{Centreline, Frame};

/// Default grass band width either side of the road, metres.
pub const DEFAULT_GRASS_M: f64 = 30.0;
/// Default metres per repeat of the road's detail texture.
pub const DEFAULT_UV_ALONG_M: f64 = 10.0;
/// Default metres per repeat of the grass's detail texture.
pub const DEFAULT_GRASS_TILE_M: f64 = 10.0;
pub use crate::grid::{DEFAULT_GRID_SLOTS, DEFAULT_PIT_BOXES};
/// Largest vertex count per ground mesh; stays under the kn5 limit.
pub(super) const MESH_VERTEX_LIMIT: usize = 60_000;
/// Most the heading may change, radians (about 0.6 degrees), over a stretch the automatic
/// placement counts as straight; also the slack for sampling noise on top of
/// [`GRID_MAX_BEND_DEG`] in the export's check.
pub(super) const STRAIGHT_TOLERANCE_RAD: f64 = 0.01;
/// Most the road may turn in all, degrees, under a grid laid along a straight with gentle
/// kinks (T-156). The grid and pits follow the road, so a gentle bend still holds them.
pub const GRID_MAX_BEND_DEG: f64 = 20.0;
/// A corner turning this many degrees or fewer is a kink that a start straight may run
/// across (T-156); the kinks in one straight turn at most [`GRID_MAX_BEND_DEG`] together.
pub const KINK_MAX_DEG: f64 = 10.0;
/// Pit boxes beside the road that the start straight still makes room for when a pit lane
/// holds the real boxes: one, so the start line keeps a stretch of road ahead of it.
pub const LANE_ROAD_BOXES: usize = 1;
/// Strips across a road with no profile (MESH-1 asks for 4 or more). Banking alone
/// keeps the road a plane across, so these are enough.
pub const ROAD_STRIPS: usize = 4;
/// Widest a road column may be when the road has a profile, metres, so a crown or
/// camber drives smoothly over the collision mesh (the road meshes are `1ROAD`).
pub const MAX_ROAD_COLUMN_M: f64 = 0.75;
/// Strips across a grass band.
pub const GRASS_STRIPS: usize = 1;

/// What to build.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneSpec {
    /// Track id, used for the root node name (`FBX: <id>.fbx`).
    pub name: String,
    /// Grass band width on each side of the road, metres.
    pub grass_width_m: f64,
    /// Metres per repeat of the road's detail texture (its multilayer `multR`, which
    /// tiles in world X and Z; T-165).
    pub uv_along_tile_m: f64,
    /// Metres per repeat of the grass's detail texture.
    pub grass_tile_m: f64,
    /// Grid slots to place, 1 to 24.
    pub grid_slots: usize,
    /// Pit boxes to place, 1 to 24, when there is no pit lane.
    pub pit_boxes: usize,
    /// Where the grid slots and the pit boxes beside the road go (T-023).
    pub grid: GridShape,
    /// The pit lane, if the track has one (T-039): its road and its boxes, which
    /// replace the boxes beside the road.
    pub pit: Option<PitScene>,
    /// Drivable off-track areas, if the track has any (ground model).
    pub ground: Option<GroundScene>,
    /// The land round the track (ground model, L 2/4). When present it replaces the
    /// fixed grass bands; the oval command, which has no land, keeps the bands.
    pub land: Option<GroundMesh>,
    /// The surface the land's grass triangles are exported as: grass, or tarmac for a
    /// paved site (ground material tarmac).
    pub land_surface: Surface,
    /// Walls, barriers and fences (T-022), stood on the ground once it is built.
    pub walls: Vec<WallBuild>,
    /// Every tree band's trees (T-043), stood on the ground once it is built.
    pub trees: Vec<Tree>,
    /// Simple placed structures (T-047), stood on the ground once it is built.
    pub structures: Vec<Structure>,
    /// The meshes custom items draw (T-276).
    pub assets: Vec<CustomAsset>,
    /// The pictures hoardings and banners show (T-277).
    pub images: Vec<DecorImage>,
    /// The kerbs (T-020), measured along the exported lap; empty for none. They lie
    /// outside the road's edges, built as their own meshes, and the grass starts past them.
    pub kerbs: KerbBands,
    /// Whether the white edge line is painted along both road edges (T-231); off
    /// unless the caller asks, as the oval command does not.
    pub edge_lines: bool,
    /// The bridges where the road passes over itself (T-220): slab, parapets, abutments
    /// and piers, built from the exported road; empty where it never does.
    pub road_structure: PitStructure,
    /// Where the sector lines cross the lap (T-024), each as a share of the lap from
    /// the start line, 0 to 1, at most two; empty for a lap timed as one sector.
    pub sector_fractions: Vec<f64>,
    /// Where the timing and scoring line (gate 0) crosses the lap, as a share of it
    /// from the start line, 0 to 1 (T-140). 0 puts it on the start line, which is
    /// the one start/finish line most tracks have; the sector lines'
    /// `sector_fractions` are measured from the timing line.
    pub timing_start: f64,
    /// The start and finish gates of a point-to-point road (T-071), which replace the
    /// lap's timing gates; `None` on a circuit. Set exactly when the road is open.
    pub ends: Option<RoadEnds>,
}

impl SceneSpec {
    /// A spec with the default sizes for a track called `name`.
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            grass_width_m: DEFAULT_GRASS_M,
            uv_along_tile_m: DEFAULT_UV_ALONG_M,
            grass_tile_m: DEFAULT_GRASS_TILE_M,
            grid_slots: DEFAULT_GRID_SLOTS,
            pit_boxes: DEFAULT_PIT_BOXES,
            grid: GridShape::default(),
            pit: None,
            ground: None,
            land: None,
            land_surface: Surface::Grass,
            walls: Vec::new(),
            trees: Vec::new(),
            structures: Vec::new(),
            assets: Vec::new(),
            images: Vec::new(),
            kerbs: KerbBands::default(),
            edge_lines: false,
            road_structure: Vec::new(),
            sector_fractions: AUTOMATIC_SECTOR_FRACTIONS.to_vec(),
            timing_start: 0.0,
            ends: None,
        }
    }

    /// How far along the road the start line is, metres: the start gate on a
    /// point-to-point road, else 0, where the export restarts a circuit.
    #[must_use]
    pub fn start_m(&self) -> f64 {
        self.ends.map_or(0.0, |e| e.start_m)
    }

    /// The markers placed along the road: the grid, and the pit boxes unless a pit
    /// lane holds them (then one, so the straight check only covers the grid).
    pub(super) fn road_markers(&self) -> MarkerLayout {
        MarkerLayout {
            grid_slots: self.grid_slots,
            pit_boxes: if self.pit.is_some() {
                LANE_ROAD_BOXES
            } else {
                self.pit_boxes
            },
        }
    }

    /// The number of pit boxes written: the lane's, or `pit_boxes` without one.
    #[must_use]
    pub fn box_count(&self) -> usize {
        self.pit.as_ref().map_or(self.pit_boxes, |p| p.boxes.len())
    }
}

/// Strips across the road for `frames`: [`ROAD_STRIPS`] for a road without a
/// profile (so such tracks export exactly as before), otherwise enough that no
/// column is wider than [`MAX_ROAD_COLUMN_M`] on the widest frame.
#[must_use]
pub fn road_strips(frames: &[Frame]) -> usize {
    // Only a profiled road needs the finer columns.
    if frames.iter().all(|f| f.profile.is_flat()) {
        return ROAD_STRIPS;
    }
    let widest = frames.iter().map(Frame::width).fold(0.0, f64::max);
    ((widest / MAX_ROAD_COLUMN_M).ceil() as usize).max(ROAD_STRIPS)
}

/// The grid, pit box and hotlap markers for `line`: the boxes on the pit lane if there
/// is one, on the grid of a point-to-point road without one (T-193), else beside the road.
fn road_markers(line: &Centreline, spec: &SceneSpec) -> Vec<Node> {
    let (counts, shape, origin) = (spec.road_markers(), &spec.grid, spec.start_m());
    match &spec.pit {
        Some(pit) => place_markers_with_pits(
            line,
            origin,
            counts,
            shape,
            &pit.boxes,
            MARKER_MATERIAL_INDEX,
        ),
        // A point-to-point road has no lane: its boxes stand on the grid, behind the gate.
        None if spec.ends.is_some() => place_markers_with_pits(
            line,
            origin,
            counts,
            shape,
            &grid_pits(line, origin, counts, shape),
            MARKER_MATERIAL_INDEX,
        ),
        None => place_markers(line, origin, counts, shape, MARKER_MATERIAL_INDEX),
    }
}

/// The timing gates: a point-to-point road is timed from its start gate to its finish gate
/// (T-071), a lap by its timing line and sector lines.
fn timing_markers(line: &Centreline, spec: &SceneSpec, sector_m: &[f64]) -> Vec<Node> {
    match spec.ends {
        Some(ends) => ab_gates(line, ends, MARKER_MATERIAL_INDEX),
        None => timing_gates(
            line,
            spec.timing_start * line.length(),
            sector_m,
            MARKER_MATERIAL_INDEX,
        ),
    }
}

/// Builds the `.kn5` for a track: road, grass and pit lane meshes named for AC's
/// surface lookup, the grid, pit, hotlap and timing dummies, then the walls and trees.
///
/// # Errors
/// [`SceneError`] for a bad spec or a mesh that cannot be built.
pub fn build_scene(
    line: &Centreline,
    spec: &SceneSpec,
    assets: SceneAssets,
) -> Result<Kn5, SceneError> {
    validate(line, spec, &assets)?;
    // The timing line is a share of the lap; the sectors are counted from it.
    if !(0.0..=1.0).contains(&spec.timing_start) {
        return Err(SceneError::Timing(TimingError::OffLap));
    }
    let sector_m =
        sector_distances(&spec.sector_fractions, line.length()).map_err(SceneError::Timing)?;
    // Materials: road, grass, the plain one for marker cubes, then the areas' if any.
    let with_kerbs = !spec.kerbs.is_empty();
    let tiles = DetailTiles::of(spec);
    let (materials, textures) = scene_materials(assets, tiles, spec.ground.is_some(), with_kerbs);
    // The macro images' layout, from the lap and the pit lane (T-165).
    let pit_frames = spec.pit.as_ref().map_or(&[][..], |p| p.lane.frames());
    let layout = TextureLayout::new(line.frames(), line.length(), pit_frames)
        .ok_or(SceneError::BadSize("road width for the texture layout"))?;
    let mut root = Node::dummy(&format!("FBX: {}.fbx", spec.name), crate::kn5::IDENTITY);
    root.children.extend(ground_nodes(line, spec, &layout)?);
    // The markers go after the ground, with the boxes on the pit lane if there is one.
    let mut markers = road_markers(line, spec);
    markers.extend(timing_markers(line, spec, &sector_m));
    // Spawns stand a set height above the ground just built, not on the centreline's idea of it.
    let ground = ground_probe(&root.children);
    stand_spawns(&mut markers, &ground, SPAWN_CLEARANCE_M);
    root.children.extend(markers);
    let mut kn5 = Kn5 {
        textures,
        materials,
        root,
        ..Kn5::default()
    };
    // Walls stand on that same ground, with their materials after the scene's own.
    add_walls(&mut kn5, &spec.walls, &ground, MESH_VERTEX_LIMIT);
    // The pit road's and the road's bridges stand on the road itself, so need no ground.
    add_structure(&mut kn5, spec, MESH_VERTEX_LIMIT);
    // So do the trees, merged by chunk of ground with one material (T-043).
    add_trees(&mut kn5, &spec.trees, &ground, MESH_VERTEX_LIMIT);
    // And the placed structures: plain visual boxes tagged with their kind (T-047).
    add_placed(
        &mut kn5,
        &spec.structures,
        &spec.images,
        &ground,
        MESH_VERTEX_LIMIT,
    );
    // Custom meshes are graphics only, so they join the visual meshes (T-276).
    add_custom(
        &mut kn5,
        &spec.structures,
        &spec.assets,
        &ground,
        MESH_VERTEX_LIMIT,
    );
    // The pit lane's paint and the edge line are visual only, after everything else.
    add_paint(&mut kn5, &scene_paint(line, spec), MESH_VERTEX_LIMIT);
    Ok(kn5)
}

mod ground;
use ground::ground_nodes;

#[cfg(test)]
mod area_tests;
#[cfg(test)]
mod edge_line_tests;
#[cfg(test)]
mod kerb_tests;
#[cfg(test)]
mod land_tests;
#[cfg(test)]
mod pit_tests;
#[cfg(test)]
mod strips_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod timing_tests;
