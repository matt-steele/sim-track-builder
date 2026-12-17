//! Drivable areas in the 3D preview (ground model G 5/5): the solved ground under
//! every area as meshes per surface, a knob at each boundary point's height, and
//! dragging a knob straight up or down to change that point's height offset. Each
//! drag is one undo step, because the editor merges repeated height edits of one point.
//! Positions are AC1 world metres (Y up), the preview's coordinates.

use std::sync::Arc;

use stb_core::editor::Document;
use stb_core::ground::{
    AreaError, AreaOutline, GroundMesh, SurfaceKind, cluster_outlines, knots, point_info,
    solve_clusters,
};
use stb_core::handle::{AxisDrag, DragConstraint, Ray};
use stb_core::layout::to_world;
use stb_core::math::{UP, Vec3};
use stb_core::scene::{land_plan, preview_meshes};
use stb_core::surface::CurveError;

use super::runoff::AREA_HANDLE_SEPARATOR;
use super::{Session, describe_error};
use crate::memo::Memo;
use crate::memo_set::MemoSet;
use crate::terrain_session::MeshArrays;

/// One cluster's solved ground (see `stb_core::ground::clusters`), or `None` for a
/// cluster whose ground cannot be solved, which is left out of the preview.
type ClusterGround = Option<Arc<GroundMesh>>;

/// Every area's outline, or why it does not build, as `Editor::runoff_outlines` gives them.
pub(super) type Outlines = Result<Vec<Result<AreaOutline, AreaError>>, CurveError>;

/// The solved area ground, kept per cluster of touching areas with the outlines each
/// was solved from, so an edit to one area re-solves only its cluster (T-162, T-163).
#[derive(Debug, Clone, Default)]
pub(super) struct AreaGround {
    /// The areas' outlines, by the document they were worked out from: the map, the
    /// Drivable areas card and the preview each ask for them on every refresh.
    outlines: Memo<Document, Outlines>,
    /// Each cluster's ground, by the cluster's outlines.
    clusters: MemoSet<Vec<AreaOutline>, ClusterGround>,
    /// The preview meshes made from them, by the clusters' change count.
    views: Memo<u64, Vec<AreaMeshView>>,
}

/// Most vertices one preview mesh holds, under Godot's and AC's 16-bit index limit.
pub const AREA_MESH_VERTEX_LIMIT: usize = 60_000;
/// How far the area meshes are drawn above their true height, metres, so they never
/// flicker against the road at the seam or the preview ground under them.
pub const AREA_PREVIEW_LIFT_M: f64 = 0.03;

/// One mesh of the solved ground, as the preview draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct AreaMeshView {
    /// Its surface's save name (`gravel`), which the preview colours it by.
    pub surface: &'static str,
    /// Its arrays, in Godot's winding.
    pub arrays: MeshArrays,
}

/// One boundary point as the 3D preview draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct AreaKnobView {
    /// The point's handle id (`a1/0`).
    pub id: String,
    /// Where the point is, at its final height.
    pub at: Vec3,
    /// Its height offset, metres.
    pub height_offset_m: f64,
}

/// A height drag in progress on one boundary point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct RunoffDrag {
    /// Turns mouse rays into metres up or down.
    constraint: AxisDrag,
    /// The point's height offset when the drag began, metres.
    start_m: f64,
}

/// Solves the clusters `groups`, side by side (`solve_clusters`); a cluster that
/// cannot be solved gives `None`.
fn solve(groups: &[&Vec<AreaOutline>]) -> Vec<ClusterGround> {
    let slices: Vec<&[AreaOutline]> = groups.iter().map(|g| g.as_slice()).collect();
    solve_clusters(&slices)
        .into_iter()
        .map(|solved| solved.ok().map(Arc::new))
        .collect()
}

/// The solved clusters `parts` as preview meshes, lifted by [`AREA_PREVIEW_LIFT_M`];
/// empty when none was solved.
fn preview_views(parts: &[ClusterGround]) -> Vec<AreaMeshView> {
    let mut mesh = GroundMesh::joined(parts.iter().flatten().map(Arc::as_ref));
    if mesh.triangles.is_empty() {
        return Vec::new();
    }
    // Lift it clear of the road and the preview ground.
    for v in &mut mesh.vertices {
        v.height_m += AREA_PREVIEW_LIFT_M;
    }
    preview_meshes(&mesh, AREA_MESH_VERTEX_LIMIT)
        .into_iter()
        .map(|(kind, part)| AreaMeshView {
            surface: kind.name(),
            arrays: MeshArrays::from_mesh(&part),
        })
        .collect()
}

impl Session {
    /// Every area's outline (`Editor::runoff_outlines`), worked out once per change to
    /// the document: the outlines depend on the document alone, and a refresh reads
    /// them several times (T-163).
    pub(super) fn runoff_outlines(&self) -> Outlines {
        let doc = self.editor.document();
        self.area_ground
            .outlines
            .get_or(doc.clone(), |_| self.editor.runoff_outlines())
    }

    /// The solved ground under every area that builds, as meshes per surface lifted by
    /// [`AREA_PREVIEW_LIFT_M`]. Empty when there are none or the ground cannot be solved.
    ///
    /// Solving is the costly part of drawing a track with many areas, so it is done
    /// per cluster of touching areas, and each cluster's ground is kept and reused
    /// while its outlines (their shape on the layout and their heights) are the same
    /// as last time, whatever else was edited. Moving one area's point re-solves only
    /// the areas it touches.
    #[must_use]
    pub fn runoff_meshes(&self) -> Vec<AreaMeshView> {
        let Ok(outlines) = self.runoff_outlines() else {
            return Vec::new();
        };
        let built: Vec<AreaOutline> = outlines.into_iter().filter_map(Result::ok).collect();
        let ground = &self.area_ground;
        let parts = ground.clusters.get_all(cluster_outlines(&built), solve);
        let mut meshes = ground
            .views
            .get_or(ground.clusters.changes(), |_| preview_views(&parts));
        // Grass lies under the land's square, which follows the road (T-165).
        if let Ok(frames) = self.editor.road_frames() {
            let plan = land_plan(&frames);
            for mesh in meshes
                .iter_mut()
                .filter(|m| m.surface == SurfaceKind::Grass.name())
            {
                mesh.arrays.apply_plan(&plan);
            }
        }
        meshes
    }

    /// The areas' outlines and their solved ground joined into one mesh (the kept per-cluster
    /// ground, so no new solve), as the export's land meets them (T-182); `None` when there
    /// are no areas or none builds.
    pub(super) fn runoff_solved(&self) -> Option<(Vec<AreaOutline>, GroundMesh)> {
        let built: Vec<AreaOutline> = self
            .runoff_outlines()
            .ok()?
            .into_iter()
            .filter_map(Result::ok)
            .collect();
        let parts = self
            .area_ground
            .clusters
            .get_all(cluster_outlines(&built), solve);
        let mesh = GroundMesh::joined(parts.iter().flatten().map(Arc::as_ref));
        (!mesh.triangles.is_empty()).then_some((built, mesh))
    }

    /// A number that changes whenever [`Session::runoff_meshes`] would return
    /// different meshes, so the preview can keep the meshes it already drew. It
    /// brings the kept ground up to date first, so it costs a solve only when the
    /// areas changed.
    #[must_use]
    pub fn runoff_ground_stamp(&self) -> u64 {
        let _ = self.runoff_meshes();
        self.area_ground.views.made()
    }

    /// Every area's boundary points at their final heights, bottom of the stack first.
    #[must_use]
    pub fn runoff_knobs(&self) -> Vec<AreaKnobView> {
        let Ok(surface) = self.editor.elevation_baseline() else {
            return Vec::new();
        };
        let (doc, layout) = (self.editor.document(), self.editor.layout());
        let kerbs = self.editor.fitting_kerb_bands();
        let mut list = Vec::new();
        for area in self.runoff_areas() {
            let Ok(spots) = knots(area, doc.ids(), layout, &surface, &kerbs) else {
                continue;
            };
            for (index, point) in area.points.iter().enumerate() {
                let Ok(info) = point_info(area, index, doc.ids(), layout, &surface) else {
                    continue;
                };
                let (x, y) = spots[index + 1];
                list.push(AreaKnobView {
                    id: format!("{}{AREA_HANDLE_SEPARATOR}{index}", area.id),
                    at: to_world(x, y) + UP * info.height_m,
                    height_offset_m: point.height_offset_m,
                });
            }
        }
        list
    }

    /// Starts dragging boundary point `id`'s height with the grabbing mouse `ray`.
    ///
    /// # Errors
    /// An unknown point, or a ray running straight down the knob's axis.
    pub fn grab_runoff(&mut self, id: &str, ray: &Ray) -> Result<(), String> {
        let knob = self
            .runoff_knobs()
            .into_iter()
            .find(|k| k.id == id)
            .ok_or_else(|| format!("no boundary point `{id}`"))?;
        let constraint =
            AxisDrag::begin(knob.at, UP, ray).ok_or("look at the knob from the side to drag it")?;
        self.runoff_drag = Some(RunoffDrag {
            constraint,
            start_m: knob.height_offset_m,
        });
        id.clone_into(&mut self.runoff_drag_id);
        Ok(())
    }

    /// Raises or lowers the grabbed point to follow `ray`. Returns whether the track
    /// changed: false with no drag, or when the ray gives no answer.
    ///
    /// # Errors
    /// A refused edit, such as a height past the limit, as text.
    pub fn drag_runoff(&mut self, ray: &Ray) -> Result<bool, String> {
        let Some(drag) = self.runoff_drag else {
            return Ok(false);
        };
        let Some(moved) = drag.constraint.update(ray) else {
            return Ok(false);
        };
        let (area, index) = Self::point_handle(&self.runoff_drag_id)?;
        let area = area.to_owned();
        let now = self.now();
        self.editor
            .set_runoff_height(&area, index, drag.start_m + moved, now)
            .map_err(describe_error)?;
        Ok(true)
    }

    /// Ends a height drag; returns whether one was in progress.
    pub fn end_runoff_drag(&mut self) -> bool {
        self.runoff_drag_id.clear();
        self.runoff_drag.take().is_some()
    }
}

#[cfg(test)]
mod tests;
