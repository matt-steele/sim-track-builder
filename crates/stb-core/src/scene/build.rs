//! Builds the whole `.kn5` for a track from its centreline.

use super::PitScene;
use super::Surface;
use super::area::{GroundScene, area_and_land_nodes};
// Re-exported here too, where the scene modules have always found it.
pub use super::error::SceneError;
use super::kerb::kerb_nodes;
use super::markers::{MarkerLayout, place_markers, place_markers_with_pits};
use super::material::kerb_material_index;
use super::material::{
    GRASS_MATERIAL_INDEX, MARKER_MATERIAL_INDEX, ROAD_MATERIAL_INDEX, SceneAssets, scene_materials,
};
use super::paint::add_paint;
use super::spawn::{SPAWN_CLEARANCE_M, ground_probe, stand_spawns};
use super::timing::timing_gates;
use super::validate::validate;
use super::wall::{WallBuild, add_walls};
use crate::grid::GridShape;
use crate::ground::GroundMesh;
use crate::kerb::KerbBands;
use crate::kn5::{Kn5, Mesh, Node};
use crate::mesh::{RibbonSpec, open_ribbon_meshes, ribbon_meshes};
use crate::timing::{AUTOMATIC_SECTOR_FRACTIONS, TimingError, sector_distances};
use crate::track::{Centreline, Frame};

/// Default grass band width either side of the road, metres.
pub const DEFAULT_GRASS_M: f64 = 30.0;
/// Default metres of road per texture repeat along the track.
pub const DEFAULT_UV_ALONG_M: f64 = 10.0;
/// Default metres per texture repeat across a grass band.
pub const DEFAULT_GRASS_TILE_M: f64 = 10.0;
pub use crate::grid::{DEFAULT_GRID_SLOTS, DEFAULT_PIT_BOXES};
/// Largest vertex count per ground mesh; stays under the kn5 limit.
const MESH_VERTEX_LIMIT: usize = 60_000;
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

/// How one ribbon is textured and cut.
#[derive(Clone, Copy)]
struct RibbonLook {
    /// Material index in the `.kn5`.
    material: i32,
    /// Metres across the ribbon per texture repeat.
    across_tile_m: f64,
    /// Strips across the ribbon.
    strips: usize,
    /// Whether the ribbon follows an open line (the pit lane) rather than the loop.
    open: bool,
}

/// What to build.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneSpec {
    /// Track id, used for the root node name (`FBX: <id>.fbx`).
    pub name: String,
    /// Grass band width on each side of the road, metres.
    pub grass_width_m: f64,
    /// Metres of track per texture repeat along the road and grass.
    pub uv_along_tile_m: f64,
    /// Metres per texture repeat across a grass band.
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
    /// Walls, barriers and fences (T-022), stood on the ground once it is built.
    pub walls: Vec<WallBuild>,
    /// The kerbs (T-020), measured along the exported lap; empty for none. They lie
    /// outside the road's edges, built as their own meshes, and the grass starts past them.
    pub kerbs: KerbBands,
    /// Where the sector lines cross the lap (T-024), each as a share of the lap from
    /// the start line, 0 to 1, at most two; empty for a lap timed as one sector.
    pub sector_fractions: Vec<f64>,
    /// Where the timing and scoring line (gate 0) crosses the lap, as a share of it
    /// from the start line, 0 to 1 (T-140). 0 puts it on the start line, which is
    /// the one start/finish line most tracks have; the sector lines'
    /// `sector_fractions` are measured from the timing line.
    pub timing_start: f64,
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
            walls: Vec::new(),
            kerbs: KerbBands::default(),
            sector_fractions: AUTOMATIC_SECTOR_FRACTIONS.to_vec(),
            timing_start: 0.0,
        }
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

/// Builds the ribbons for one surface and names each mesh `<sector><KEY><n>`.
fn named_ribbons(
    line: &Centreline,
    surface: Surface,
    range: &dyn Fn(&Frame) -> (f64, f64),
    spec: &SceneSpec,
    look: RibbonLook,
    counter: &mut usize,
) -> Result<Vec<Node>, SceneError> {
    let ribbon = RibbonSpec {
        lateral_range: range,
        uv_along_tile_m: spec.uv_along_tile_m,
        uv_across_tile_m: look.across_tile_m,
        strips: look.strips,
        material: look.material,
        max_vertices: MESH_VERTEX_LIMIT,
    };
    let meshes: Vec<Mesh> = if look.open {
        open_ribbon_meshes(line, &ribbon)
    } else {
        ribbon_meshes(line, &ribbon)
    }
    .map_err(SceneError::Mesh)?;
    // Number each chunk: sector counts within the surface, the object number across all.
    Ok(meshes
        .into_iter()
        .enumerate()
        .map(|(i, mesh)| {
            *counter += 1;
            Node::mesh(&surface.mesh_name(i + 1, *counter), mesh)
        })
        .collect())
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

/// A lateral range at a frame, as [`RibbonSpec::lateral_range`] takes.
type Range<'a> = &'a dyn Fn(&Frame) -> (f64, f64);

/// The ground meshes: the road, a grass band beyond each edge (unless there is land),
/// the pit lane's road on its own open line if there is one, then the areas, the
/// land and the kerbs, numbered in that order.
fn ground_nodes(line: &Centreline, spec: &SceneSpec) -> Result<Vec<Node>, SceneError> {
    // The road keeps its full width; the kerbs lie outside it.
    let road = |f: &Frame| (-f.half_width_right, f.half_width_left);
    let pit_road = road;
    // Each grass band starts past the kerbs and any area beside them.
    let left = |f: &Frame| spec.grass_range(true, f);
    let right = |f: &Frame| spec.grass_range(false, f);
    // The road texture spans the road once across; grass repeats every `grass_tile_m`.
    let road_look = RibbonLook {
        material: ROAD_MATERIAL_INDEX,
        across_tile_m: line.mean_width(),
        strips: road_strips(line.frames()),
        open: false,
    };
    let grass_look = RibbonLook {
        material: GRASS_MATERIAL_INDEX,
        across_tile_m: spec.grass_tile_m,
        strips: GRASS_STRIPS,
        open: false,
    };
    let pit_look = |lane: &Centreline| RibbonLook {
        open: true,
        strips: road_strips(lane.frames()),
        ..road_look
    };
    let mut ribbons: Vec<(&Centreline, Surface, Range, RibbonLook)> =
        vec![(line, Surface::Road, &road, road_look)];
    if spec.land.is_none() {
        ribbons.push((line, Surface::Grass, &left, grass_look));
        ribbons.push((line, Surface::Grass, &right, grass_look));
    }
    ribbons.extend(
        spec.pit
            .iter()
            .map(|p| (&p.lane, Surface::Pit, &pit_road as Range, pit_look(&p.lane))),
    );
    let mut count = 0;
    let mut nodes = Vec::new();
    for (on, surface, range, look) in ribbons {
        nodes.extend(named_ribbons(on, surface, range, spec, look, &mut count)?);
    }
    // The areas and the land, then the kerbs last, so a track without kerbs exports
    // exactly as before.
    nodes.extend(area_and_land_nodes(spec, MESH_VERTEX_LIMIT, &mut count));
    let kerb_material = kerb_material_index(spec.ground.is_some());
    nodes.extend(kerb_nodes(
        line,
        &spec.kerbs,
        kerb_material,
        MESH_VERTEX_LIMIT,
        &mut count,
    ));
    Ok(nodes)
}

/// Builds the `.kn5` for a track: road, grass and pit lane meshes named for AC's
/// surface lookup, the grid, pit, hotlap and timing dummies, then the walls.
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
    let (materials, textures) = scene_materials(assets, spec.ground.is_some(), with_kerbs);
    let mut root = Node::dummy(&format!("FBX: {}.fbx", spec.name), crate::kn5::IDENTITY);
    root.children.extend(ground_nodes(line, spec)?);
    // The markers go after the ground, with the boxes on the pit lane if there is one.
    let (counts, shape) = (spec.road_markers(), &spec.grid);
    let mut markers = match &spec.pit {
        Some(pit) => {
            place_markers_with_pits(line, counts, shape, &pit.boxes, MARKER_MATERIAL_INDEX)
        }
        None => place_markers(line, counts, shape, MARKER_MATERIAL_INDEX),
    };
    let timing_m = spec.timing_start * line.length();
    markers.extend(timing_gates(
        line,
        timing_m,
        &sector_m,
        MARKER_MATERIAL_INDEX,
    ));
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
    // The pit lane's paint is visual only, after everything else.
    if let Some(pit) = &spec.pit {
        add_paint(&mut kn5, &pit.paint, MESH_VERTEX_LIMIT);
    }
    Ok(kn5)
}

#[cfg(test)]
mod area_tests;
#[cfg(test)]
mod kerb_tests;
#[cfg(test)]
mod land_tests;
#[cfg(test)]
mod strips_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod timing_tests;
