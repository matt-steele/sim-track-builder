//! The land in an export (ground model, L 2/4): built last, round the exported road,
//! the pit lane and the drivable areas, from the document's terrain points. It
//! replaces the fixed grass bands. A collision-only boundary wall closes the land's
//! playable edge (T-091), and the land falls away past it (T-217).

use super::state::Editor;
use crate::export::{ExportError, ExportSpec};
use crate::ground::{LandSources, LandSpec, Landform, build_land_shaped, snapped_outlines};
use crate::kerb::KerbBands;
use crate::layout::{Layout, PlanPoint};
use crate::pit::road_beams;
use crate::scene::{PitScene, boundary_walls, road_strips};
use crate::surface::RoadSurface;
use crate::terrain::{Overpasses, RoadSample};
use crate::track::Centreline;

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
            // The land leaves out the areas as they were built, their edges snapped (T-249).
            let rings = PitScene::rings_of(spec.scene.pit.as_ref());
            let outlines = snapped_outlines(&self.area_outlines(surface)?, &rings);
            sources.add_areas_beside(&ground.mesh, &outlines, &lane_seams);
        }
        add_road(&mut sources, road, &spec.scene.kerbs);
        let doc = self.document();
        let land = Landform::with_curves(doc.terrain_points(), doc.terrain_curves())
            .with_relief(doc.relief())
            .with_imported(doc.imported_ground());
        let land_spec = self.document().land_blend().land(LandSpec::default());
        // With the road fitted to the terrain, each seam holds and falls off as its own
        // hold and falloff say (T-228); otherwise the plain falloff settings apply.
        let shapes = self.land_shapes();
        let layout = self.layout();
        let lookup = |p: PlanPoint| {
            shapes
                .as_ref()
                .map(|s| (s.at_plan(p), outward_slope(surface, layout, p)))
        };
        let mesh = build_land_shaped(
            &sources,
            &land,
            &land_spec,
            shapes.is_some().then_some(&lookup),
        )?;
        // The world's edge is walled in (T-091), after the walls the user placed.
        if !self.document().details().no_boundary_wall {
            spec.scene.walls.extend(boundary_walls(&mesh));
        }
        spec.scene.land = Some(mesh);
        // A tarmac ground is paved: its land grips like the road.
        spec.scene.land_surface = self.document().ground_material().land_surface();
        // The bridges, and tunnels under them, where the road passes over itself (T-220, T-192).
        spec.scene.road_structure = road_beams(
            road.frames(),
            !road.is_open(),
            (
                &self.document().road_bridge(),
                &self.document().road_tunnel(),
            ),
        );
        Ok(spec)
    }
}

/// The road's rise per metre outward beside the edge nearest plan point `p`: its banking and
/// profile slope at that edge, signed away from the road (T-228). The land carries this slope
/// over its hold, so it continues along the road's own tangent.
fn outward_slope(surface: &dyn RoadSurface, layout: &Layout, p: PlanPoint) -> f64 {
    // Step 1: where along the road and on which side the point lies.
    let (s, lateral) = layout.position_of(p.0, p.1, None);
    let half = layout.track_at(s).half_width;
    // Step 2: the slope rising to the left at that edge, then flipped for the right side.
    let rise_left = surface.section(s).cross_slope(half, half)
        + surface
            .profile(s)
            .slope_at(half.copysign(lateral), half, half);
    rise_left * lateral.signum()
}

/// Adds the exported `road` with its `kerbs` to `sources`: a circuit's two edge loops,
/// or a point-to-point road's outline (T-071). Where the road passes over itself the
/// land leaves room under the bridge decks (T-129, T-220).
fn add_road(sources: &mut LandSources, road: &Centreline, kerbs: &KerbBands) {
    if !road.is_open() {
        sources.add_circuit(road, kerbs);
        return;
    }
    // Step 1: which frames are bridge decks over another stretch of the road.
    let samples: Vec<RoadSample> = road.frames().iter().map(RoadSample::from_frame).collect();
    let overpasses = Overpasses::find(&samples);
    let decks: Vec<bool> = (0..samples.len()).map(|i| overpasses.is_clear(i)).collect();
    // Step 2: the outline, with the decks left as bridges.
    sources.add_open_kerbed(road, kerbs, road_strips(road.frames()), &decks);
}

#[cfg(test)]
mod boundary_tests;
#[cfg(test)]
mod falloff_tests;
#[cfg(test)]
mod open_tests;
#[cfg(test)]
mod shape_tests;
#[cfg(test)]
mod tarmac_tests;
#[cfg(test)]
mod tests;
