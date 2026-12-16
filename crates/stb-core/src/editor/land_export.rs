//! The land in an export (ground model, L 2/4): built last, round the exported road,
//! the pit lane and the drivable areas, from the document's terrain points. It
//! replaces the fixed grass bands. A boundary wall closes the land's edge (T-091).

use super::state::Editor;
use crate::export::{ExportError, ExportSpec};
use crate::ground::{LandSources, LandSpec, Landform, build_land};
use crate::scene::{boundary_walls, road_strips};
use crate::surface::RoadSurface;
use crate::track::Centreline;

impl Editor {
    /// `spec` with the land round `road` (the exported lap), the scene's kerbs, pit lane
    /// and areas (so call it after those are in `spec`), shaped by the terrain points.
    ///
    /// # Errors
    /// [`ExportError::Area`] for an area that cannot be built, or
    /// [`ExportError::Land`] if the land cannot be built.
    pub(super) fn with_land(
        &self,
        mut spec: ExportSpec,
        road: &Centreline,
        surface: &dyn RoadSurface,
    ) -> Result<ExportSpec, ExportError> {
        // Seams in the order they should win where they cross: pit, areas, road last
        // (its kerbs' outer edge where it has kerbs).
        let mut sources = LandSources::default();
        if let Some(pit) = &spec.scene.pit {
            sources.add_open_road(&pit.lane, road_strips(pit.lane.frames()));
        }
        if let Some(ground) = &spec.scene.ground {
            sources.add_areas(&ground.mesh, &self.area_outlines(surface)?);
        }
        sources.add_circuit(road, &spec.scene.kerbs);
        let land = Landform::new(self.document().terrain_points());
        let land_spec = self.document().land_blend().land(LandSpec::default());
        let mesh = build_land(&sources, &land, &land_spec)?;
        // The world's edge is walled in (T-091), after the walls the user placed.
        spec.scene.walls.extend(boundary_walls(&mesh));
        spec.scene.land = Some(mesh);
        Ok(spec)
    }
}

#[cfg(test)]
mod tests;
