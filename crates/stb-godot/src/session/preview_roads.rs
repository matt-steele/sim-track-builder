//! The roads besides the main one that the 3D preview's ground meets (T-182): the pit
//! lane's stretches on the ground and the drivable areas' outer edges, gathered as the
//! export's land gathers them, so the preview grades the ground between them and the
//! road the same way.

use stb_core::ground::LandSources;
use stb_core::scene::PitScene;
use stb_core::terrain::RoadSample;

use super::Session;
use crate::terrain_session::{pit_chains, seam_chains};

impl Session {
    /// The pit lane's stretches on the ground and the areas' outer edges as chains for the
    /// preview's ground fit; empty with neither. An area's edge along the pit lane is the
    /// lane's own, so it is left out as in the export.
    #[must_use]
    pub fn preview_other_roads(&self) -> Vec<Vec<RoadSample>> {
        // Step 1: the pit lane, and the edges the areas share with it.
        let pit = self.pit_scene();
        let mut chains = pit.as_ref().map(pit_chains).unwrap_or_default();
        let lane_seams = pit.as_ref().map(PitScene::ground_seams).unwrap_or_default();
        // Step 2: the areas' outer edges, as the export's land gathers them.
        if let Some((outlines, mesh)) = self.runoff_solved() {
            let mut sources = LandSources::default();
            sources.add_areas_beside(&mesh, &outlines, &lane_seams);
            chains.extend(seam_chains(&sources.seams));
        }
        chains
    }
}

#[cfg(test)]
mod tests;
