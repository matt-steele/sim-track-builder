//! The land in an export (ground model, L 2/4): built last, round the exported road,
//! the pit lane and the drivable areas, from the document's terrain points. It
//! replaces the fixed grass bands. A boundary wall closes the land's edge (T-091).

use super::state::Editor;
use crate::export::{ExportError, ExportSpec};
use crate::ground::LAND_MARGIN_M;
use crate::ground::{LandSources, LandSpec, Landform, build_land};
use crate::kerb::KerbBands;
use crate::scene::{WallBuild, boundary_walls, boundary_walls_in, road_strips};
use crate::surface::RoadSurface;
use crate::terrain::{Overpasses, RoadSample};
use crate::track::Centreline;

/// Why a point-to-point road that crosses over itself cannot be exported yet.
pub const NO_OVERPASS: &str = "a road that passes over itself is not supported yet";

impl Editor {
    /// `spec` with the land round `road` (the exported lap), the scene's kerbs, pit lane
    /// and areas (so call it after those are in `spec`), shaped by the terrain points, curves,
    /// relief and imported ground.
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
        let mut lane_seams = Vec::new();
        if let Some(pit) = &spec.scene.pit {
            sources.add_open_road(&pit.lane, road_strips(pit.lane.frames()), &pit.decks);
            // The areas were cut out of the lane, so they share its edges (T-212).
            lane_seams = pit.ground_seams();
        }
        if let Some(ground) = &spec.scene.ground {
            let outlines = self.area_outlines(surface)?;
            sources.add_areas_beside(&ground.mesh, &outlines, &lane_seams);
        }
        add_road(&mut sources, road, &spec.scene.kerbs)?;
        let doc = self.document();
        let land = Landform::with_curves(doc.terrain_points(), doc.terrain_curves())
            .with_relief(doc.relief())
            .with_imported(doc.imported_ground());
        let land_spec = self.document().land_blend().land(LandSpec::default());
        let mesh = build_land(&sources, &land, &land_spec)?;
        // The world's edge is walled in (T-091), after the walls the user placed.
        if !self.document().details().no_boundary_wall {
            spec.scene.walls.extend(boundary_walls(&mesh));
        }
        spec.scene.land = Some(mesh);
        Ok(spec)
    }

    /// The boundary wall as the 3D preview draws it (T-091): round the road's box plus
    /// the land's margin, which is where the export's land ends unless areas reach
    /// further. None when the track leaves the wall out.
    #[must_use]
    pub fn boundary_builds(&self) -> Vec<WallBuild> {
        if self.document().details().no_boundary_wall {
            return Vec::new();
        }
        // Step 1: the road's box, widened by the land's margin.
        let edge = self.layout().samples.iter().fold(
            (
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ),
            |(x0, y0, x1, y1), s| {
                (
                    x0.min(s.pose.x),
                    y0.min(s.pose.y),
                    x1.max(s.pose.x),
                    y1.max(s.pose.y),
                )
            },
        );
        let m = LAND_MARGIN_M;
        boundary_walls_in((edge.0 - m, edge.1 - m, edge.2 + m, edge.3 + m))
    }
}

/// Adds the exported `road` with its `kerbs` to `sources`: a circuit's two edge loops,
/// or a point-to-point road's outline (T-071).
///
/// # Errors
/// [`ExportError::PointToPoint`] for a point-to-point road that passes over itself,
/// whose bridge the land does not leave room under yet.
fn add_road(
    sources: &mut LandSources,
    road: &Centreline,
    kerbs: &KerbBands,
) -> Result<(), ExportError> {
    if !road.is_open() {
        sources.add_circuit(road, kerbs);
        return Ok(());
    }
    let samples: Vec<RoadSample> = road.frames().iter().map(RoadSample::from_frame).collect();
    if Overpasses::find(&samples).any() {
        return Err(ExportError::PointToPoint(NO_OVERPASS));
    }
    sources.add_open_kerbed(road, kerbs, road_strips(road.frames()), &[]);
    Ok(())
}

#[cfg(test)]
mod boundary_tests;
#[cfg(test)]
mod tests;
