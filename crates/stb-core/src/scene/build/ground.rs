//! The scene's ground meshes: road, grass bands, pit lane, areas, land and kerbs,
//! named for AC's surface lookup and laid out over the texture layout (T-165).

use super::{GRASS_STRIPS, MESH_VERTEX_LIMIT, SceneError, SceneSpec, road_strips};
use crate::kn5::{Mesh, Node};
use crate::mesh::{AtlasRun, PlanFrame, RibbonSpec, RibbonUv, open_ribbon_meshes, ribbon_meshes};
use crate::scene::PitScene;
use crate::scene::Surface;
use crate::scene::area::area_and_land_nodes;
use crate::scene::kerb::kerb_nodes;
use crate::scene::layout::TextureLayout;
use crate::scene::material::{GRASS_MATERIAL_INDEX, ROAD_MATERIAL_INDEX, kerb_material_index};
use crate::track::{Centreline, Frame};

/// How one ribbon is textured and cut.
#[derive(Clone, Copy)]
struct RibbonLook<'a> {
    /// Material index in the `.kn5`.
    material: i32,
    /// How its UVs are laid out (T-165).
    uv: &'a dyn RibbonUv,
    /// Strips across the ribbon.
    strips: usize,
    /// Whether the ribbon follows an open line (the pit lane, or a point-to-point road)
    /// rather than the loop.
    open: bool,
}

/// Builds the ribbons for one surface and names each mesh `<sector><KEY><n>`.
fn named_ribbons(
    line: &Centreline,
    surface: Surface,
    range: &dyn Fn(&Frame) -> (f64, f64),
    look: RibbonLook,
    counter: &mut usize,
) -> Result<Vec<Node>, SceneError> {
    let ribbon = RibbonSpec {
        lateral_range: range,
        uv: look.uv,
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

/// A lateral range at a frame, as [`RibbonSpec::lateral_range`] takes.
type Range<'a> = &'a dyn Fn(&Frame) -> (f64, f64);

/// The pit lane's stretches, `PIT` only inside the limiter's zone, each with its run in
/// the atlas carrying on from where the stretch before it ended.
fn pit_stretches<'a>(
    spec: &SceneSpec,
    pit_run: &AtlasRun<'a>,
) -> Vec<(Surface, Centreline, AtlasRun<'a>)> {
    spec.pit
        .iter()
        .flat_map(PitScene::stretches)
        .map(|(surface, lane, from_m)| {
            let run = AtlasRun {
                offset_m: pit_run.offset_m + from_m,
                ..*pit_run
            };
            (surface, lane, run)
        })
        .collect()
}

/// The ground meshes: the road, a grass band beyond each edge (unless there is land),
/// the pit lane's road on its own open line if there is one, then the areas, the
/// land and the kerbs, numbered in that order, with UVs from `layout`.
pub(super) fn ground_nodes(
    line: &Centreline,
    spec: &SceneSpec,
    layout: &TextureLayout,
) -> Result<Vec<Node>, SceneError> {
    // The road keeps its full width; the kerbs lie outside it.
    let road = |f: &Frame| (-f.half_width_right, f.half_width_left);
    let pit_road = road;
    // Each grass band starts past the kerbs and any area beside them.
    let left = |f: &Frame| spec.grass_range(true, f);
    let right = |f: &Frame| spec.grass_range(false, f);
    // The road and pit lane lie in the road's atlas; grass bands under the land's square.
    let (lap_run, pit_run) = (layout.lap_run(), layout.pit_run());
    let road_look = RibbonLook {
        material: ROAD_MATERIAL_INDEX,
        uv: &lap_run,
        strips: road_strips(line.frames()),
        open: line.is_open(),
    };
    let grass_look = RibbonLook {
        material: GRASS_MATERIAL_INDEX,
        uv: &layout.plan,
        strips: GRASS_STRIPS,
        open: line.is_open(),
    };
    let pit_look = |lane: &Centreline| RibbonLook {
        open: true,
        uv: &pit_run,
        strips: road_strips(lane.frames()),
        ..road_look
    };
    let mut ribbons: Vec<(&Centreline, Surface, Range, RibbonLook)> =
        vec![(line, Surface::Road, &road, road_look)];
    if spec.land.is_none() {
        ribbons.push((line, Surface::Grass, &left, grass_look));
        ribbons.push((line, Surface::Grass, &right, grass_look));
    }
    let stretches = pit_stretches(spec, &pit_run);
    for (surface, lane, run) in &stretches {
        let look = RibbonLook {
            uv: run,
            ..pit_look(lane)
        };
        ribbons.push((lane, *surface, &pit_road as Range, look));
    }
    let mut count = 0;
    let mut nodes = Vec::new();
    for (on, surface, range, look) in ribbons {
        nodes.extend(named_ribbons(on, surface, range, look, &mut count)?);
    }
    nodes.extend(area_land_and_kerb_nodes(
        line,
        spec,
        &layout.plan,
        &mut count,
    ));
    Ok(nodes)
}

/// The areas and the land (grass laid out under `plan`), then the kerbs last, so a
/// track without kerbs exports exactly as before; numbered on from `count`.
fn area_land_and_kerb_nodes(
    line: &Centreline,
    spec: &SceneSpec,
    plan: &PlanFrame,
    count: &mut usize,
) -> Vec<Node> {
    let mut nodes = area_and_land_nodes(spec, plan, MESH_VERTEX_LIMIT, count);
    let kerb_material = kerb_material_index(spec.ground.is_some());
    nodes.extend(kerb_nodes(
        line,
        &spec.kerbs,
        kerb_material,
        MESH_VERTEX_LIMIT,
        count,
    ));
    nodes
}
