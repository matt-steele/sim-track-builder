//! Building a track folder from the editor's state: the one sequence (centreline →
//! prepare → racing line AI → build → verify) that the CLI and the Godot app share,
//! so both always export the same way.

mod main_road;
mod open_road;

use super::history::History;
use super::state::Editor;
use crate::export::{
    ExportError, ExportSpec, TrackFile, TrackFiles, build_track_files_with_macro, road_textures,
    verify,
};
use crate::grid::GridShape;
use crate::ground::{AreaOutline, clearance, ground_mesh_around, outline};
use crate::kerb::KerbBands;
use crate::pit::Side;
use crate::pit::{PitExportError, pit_export, pit_lane_scene};
use crate::scene::{
    GroundScene, MarkerLayout, PitScene, marker_extent, outer_edges, tree_atlas_dds,
};
use crate::surface::RoadSurface;
use crate::track::{Centreline, Frame, ThinSpec};
use main_road::MainRoad;
use std::panic::resume_unwind;

/// Extension of the save file placed in an export's folder.
pub const SOURCE_EXTENSION: &str = "stbtrack";

/// A built and checked track folder, ready to write.
#[derive(Debug)]
pub struct BuiltTrack {
    /// The folder's files.
    pub files: TrackFiles,
    /// The lap length of the exported road, in metres.
    pub length_m: f64,
    /// The grid slots and pit boxes written, which may be fewer than asked for
    /// when the longest straight is short (or, with a pit lane, its body).
    pub markers: MarkerLayout,
    /// Whether the folder has a pit lane, whose boxes are its own and not cut to the straight.
    pub has_pit_lane: bool,
    /// The grid slots and pit boxes that were asked for (with a pit lane, its boxes).
    pub wanted: MarkerLayout,
    /// Where the slots and boxes were placed (T-023).
    pub grid: GridShape,
}

impl BuiltTrack {
    /// A note for the user when fewer grid slots or pit boxes were written than were
    /// asked for, saying how long a straight the full count needs.
    #[must_use]
    pub fn marker_note(&self) -> Option<String> {
        let wanted = self.wanted;
        if self.markers == wanted {
            return None;
        }
        let (behind, ahead) = marker_extent(wanted, &self.grid);
        Some(format!(
            "The longest straight fits {} grid slots and {} pit boxes; {} and {} need a straight of {:.0} m.",
            self.markers.grid_slots,
            self.markers.pit_boxes,
            wanted.grid_slots,
            wanted.pit_boxes,
            behind + ahead
        ))
    }
}

impl BuiltTrack {
    /// Adds the track's own save file (`<id>.stbtrack`) to the folder, so the export can
    /// be opened again for editing (T-041). AC ignores files it does not know.
    pub fn embed_source(&mut self, save_text: String) {
        self.files.files.push(TrackFile {
            path: format!("{}.{SOURCE_EXTENSION}", self.files.id),
            bytes: save_text.into_bytes(),
        });
    }
}

impl Editor {
    /// A copy of the editor to build an export from somewhere else, such as a
    /// background thread (T-051): the same document, layout and racing line, but no
    /// undo history, selection or gesture. It is cheap to make because the history,
    /// the largest part of an editor, is left behind.
    #[must_use]
    pub fn export_snapshot(&self) -> Self {
        Self {
            doc: self.doc.clone(),
            layout: self.layout.clone(),
            history: History::default(),
            selected: None,
            anchor: None,
            line: self.line.clone(),
        }
    }

    /// Builds and checks the track folder for the current layout, with the AI on the
    /// racing line. `spec` may be adjusted (e.g. grass width) the way export needs; its
    /// grid slots, pit boxes and their shape come from the document's grid design (T-023).
    ///
    /// # Errors
    /// Returns an [`ExportError`] naming the stage that failed.
    pub fn build_export(&self, spec: &ExportSpec) -> Result<BuiltTrack, ExportError> {
        // The road surface (elevation and profile), measured from the layout's start.
        let surface = self.road_surface()?;
        let spec = self.with_grid(&self.document().details().apply(spec));
        // The sun's path and the place, for lighting.ini and the geotags (T-SKY).
        let spec = self.document().with_sky(spec);
        // The land's ground material (T-216).
        let spec = self.document().with_ground_material(spec);
        // The white edge line along both road edges (T-231).
        let spec = self.document().with_edge_lines(spec);
        // Fit the raised road for export: start line on a straight, grass width that
        // fits; a point-to-point road gets its start and finish gates (T-071).
        let (road, spec) = self.prepare_road(&surface, &spec)?;
        // The kerbs on that lap: the ground beyond the road starts at their outer edge.
        let kerbs = self.export_kerbs(&road)?;
        // Space the road's cross-sections by its shape (T-025): close in tight turns
        // and over crests, up to 2 m apart on plain stretches. The start line stays,
        // and so does a frame at every bend in the kerbs' outer edge.
        let road = thin_with_kerbs(&road, &kerbs);
        let ai_line = self.export_ai_line(&road, &surface)?;
        let spec = self.with_pit_lane(spec, &ai_line, &surface)?;
        // The road's textures need only the lap, the AI line and the pit lane, so they
        // are made on another thread while the scenery (mostly the land) builds (T-029).
        let ahead = spec.clone();
        let (spec, road_macro) = std::thread::scope(|scope| {
            let textures = scope.spawn(|| road_textures(&road, &ai_line, &ahead));
            // The tree atlas is made once per run; start it now if the trees need it.
            if !self.document().tree_bands().is_empty() {
                scope.spawn(tree_atlas_dds);
            }
            let spec = self.with_scenery(spec, kerbs, &road, &surface);
            // The texture thread only panics if painting did; carry that panic here.
            match textures.join() {
                Ok(made) => (spec, made),
                Err(panic) => resume_unwind(panic),
            }
        });
        let spec = spec?;
        let files = build_track_files_with_macro(&road, &ai_line, &spec, road_macro?)?;
        verify(&files)?;
        // A pit lane's boxes are its own, not cut to the straight, so they are what was asked for.
        let boxes = spec.scene.box_count();
        let has_pit_lane = spec.scene.pit.is_some();
        let wanted = self.document().wanted_markers();
        Ok(BuiltTrack {
            files,
            length_m: road.length(),
            markers: MarkerLayout {
                grid_slots: spec.scene.grid_slots,
                pit_boxes: boxes,
            },
            has_pit_lane,
            wanted: MarkerLayout {
                pit_boxes: if has_pit_lane {
                    boxes
                } else {
                    wanted.pit_boxes
                },
                ..wanted
            },
            grid: spec.scene.grid,
        })
    }

    /// `spec` with the scenery round the road `road`: its `kerbs`, the drivable areas,
    /// the land, the walls, the trees, the timing lines and the named corners, on `surface`.
    ///
    /// # Errors
    /// [`ExportError`] naming the part of the scenery that failed.
    fn with_scenery(
        &self,
        mut spec: ExportSpec,
        kerbs: KerbBands,
        road: &Centreline,
        surface: &dyn RoadSurface,
    ) -> Result<ExportSpec, ExportError> {
        // Kerbs first: the areas and the land start at their outer edge.
        spec.scene.kerbs = kerbs;
        let spec = self.with_ground(spec, road, surface)?;
        let spec = self.with_land(spec, road, surface)?;
        let spec = self.with_walls(spec, surface)?;
        let spec = self.with_trees(spec)?;
        let spec = self.with_timing(spec, road);
        Ok(self.with_corner_sections(spec, road))
    }

    /// `spec` with the grid slots, pit boxes and their shape from the document's grid
    /// design (T-023).
    fn with_grid(&self, spec: &ExportSpec) -> ExportSpec {
        let design = self.document().grid();
        let mut spec = spec.clone();
        spec.scene.grid_slots = design.slots;
        spec.scene.pit_boxes = design.boxes;
        spec.scene.grid = design.shape;
        spec
    }

    /// `spec` with the track's pit lane, if it has one: its road and boxes in the
    /// scene and its AI line beside the racing line `ai_line` (T-039). The lane sits
    /// on the main road's heights from `surface` (see [`MainRoad`]).
    ///
    /// # Errors
    /// [`ExportError::Pit`] if the pit lane does not build or cannot be exported.
    fn with_pit_lane(
        &self,
        mut spec: ExportSpec,
        ai_line: &Centreline,
        surface: &dyn RoadSurface,
    ) -> Result<ExportSpec, ExportError> {
        let (Some(pit), Some(shape)) = (self.document().pit_lane(), self.pit_shape()) else {
            return Ok(spec);
        };
        let shape = shape.map_err(PitExportError::Shape)?;
        let ground = MainRoad {
            layout: self.layout(),
            surface,
        };
        let export = pit_export(pit, &shape, ai_line, &ground)?;
        spec.scene.pit = Some(export.scene);
        spec.pit_ai = Some(export.ai);
        Ok(spec)
    }
}

impl Editor {
    /// The pit lane's road and boxes as the export builds them, on the main road's
    /// heights; the 3D preview draws these. `None` when the track has no pit lane or
    /// the lane does not build or cannot be exported (the map says why).
    #[must_use]
    pub fn pit_scene(&self) -> Option<PitScene> {
        let spec = self.document().pit_lane()?;
        let shape = self.pit_shape()?.ok()?;
        let surface = self.road_surface().ok()?;
        let ground = MainRoad {
            layout: self.layout(),
            surface: &surface,
        };
        pit_lane_scene(spec, &shape, &ground).ok()
    }

    /// `spec` with the track's drivable off-track areas, if it has any: their solved
    /// ground mesh, and how far they reach beyond each edge measured from the start
    /// line of `road` (the exported lap), so the grass bands give way to them. The pit
    /// lane's ground is the lane's, not an area's: areas end on its edge (T-212).
    ///
    /// # Errors
    /// [`ExportError::Area`] naming the first area that cannot be built, or
    /// [`ExportError::Ground`] if the areas cannot be triangulated.
    fn with_ground(
        &self,
        mut spec: ExportSpec,
        road: &Centreline,
        surface: &dyn RoadSurface,
    ) -> Result<ExportSpec, ExportError> {
        if self.document().runoff_areas().is_empty() {
            return Ok(spec);
        }
        let layout = self.layout();
        let outlines = self.area_outlines(surface)?;
        // The export's lap starts at its start line; find where that is on the layout.
        let start = road.frames()[0].position;
        let (start_s, _) = layout.position_of(start.x, -start.z, None);
        spec.scene.ground = Some(GroundScene {
            mesh: ground_mesh_around(&outlines, &PitScene::rings_of(spec.scene.pit.as_ref()))?,
            clearance: clearance(&outlines, layout, &self.fitting_kerb_bands())
                .starting_at(start_s),
        });
        Ok(spec)
    }

    /// Every area resolved onto the layout and the road heights of `surface`, starting
    /// past the kerbs.
    ///
    /// # Errors
    /// [`ExportError::Area`] naming the first area that cannot be built.
    pub(super) fn area_outlines(
        &self,
        surface: &dyn RoadSurface,
    ) -> Result<Vec<AreaOutline>, ExportError> {
        let doc = self.document();
        let kerbs = self.fitting_kerb_bands();
        doc.runoff_areas()
            .iter()
            .map(|a| {
                outline(a, doc.ids(), self.layout(), surface, &kerbs)
                    .map_err(|e| ExportError::Area(a.name.clone(), e))
            })
            .collect()
    }
}

impl Editor {
    /// `spec` with the named corners as parts of `road`, the exported lap, whose start
    /// line may not be the layout's start (T-041). A point-to-point road starts where
    /// the layout does, so its parts never run over the start (T-071).
    fn with_corner_sections(&self, mut spec: ExportSpec, road: &Centreline) -> ExportSpec {
        // The export's lap starts at its start line; find where that is on the layout.
        let start = road.frames()[0].position;
        let start_s = if road.is_open() {
            0.0
        } else {
            self.layout().position_of(start.x, -start.z, None).0
        };
        spec.sections = self.lap_sections(start_s);
        spec
    }

    /// The track's kerbs (T-020) measured along `road` (the exported lap), whose start
    /// line may not be the layout's start. None when the track has no kerbs.
    ///
    /// # Errors
    /// [`ExportError::Kerb`] for a kerb that does not fit the layout.
    fn export_kerbs(&self, road: &Centreline) -> Result<KerbBands, ExportError> {
        if self.document().kerbs().is_empty() {
            return Ok(KerbBands::default());
        }
        // The export's lap starts at its start line; find where that is on the layout.
        let start = road.frames()[0].position;
        let (start_s, _) = self.layout().position_of(start.x, -start.z, None);
        Ok(self.kerb_bands()?.starting_at(start_s))
    }
}

/// `road` thinned for export (T-025), keeping a frame at every bend in the kerbs'
/// outer edge (`kerbs` measured along `road`) and measuring the thinning across to
/// that edge, so the kerb meshes and the ground beyond meet it exactly.
fn thin_with_kerbs(road: &Centreline, kerbs: &KerbBands) -> Centreline {
    let bends: Vec<f64> = [Side::Left, Side::Right]
        .into_iter()
        .flat_map(|side| kerbs.bends(side))
        .collect();
    let edges = |f: &Frame| outer_edges(kerbs, f);
    road.with_frames_at(&bends)
        .thinned_with(ThinSpec::DEFAULT, &edges)
}

#[cfg(test)]
mod area_tests;
#[cfg(test)]
mod details_tests;
#[cfg(test)]
mod grid_tests;
#[cfg(test)]
mod kerb_tests;
#[cfg(test)]
mod pit_tests;
#[cfg(test)]
mod profile_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod thin_tests;
