//! The other roads the preview ground meets (T-182): the pit lane's stretches on the ground
//! and the outer edges of the drivable areas, which the export's land meets as well as
//! the main road. Feeding them to the fit makes the preview grade the ground between
//! them and the road as the export does, instead of falling away from the road alone.

use stb_core::ground::GroundVertex;
use stb_core::math::Vec3;
use stb_core::scene::PitScene;
use stb_core::surface::CrossProfile;
use stb_core::terrain::RoadSample;

use super::TerrainSession;

/// Fewest samples a chain needs to make a segment.
const MIN_CHAIN_SAMPLES: usize = 2;

/// The pit lane's stretches on the ground as chains: its frames, split where it crosses
/// on a bridge deck (a deck shapes no ground, T-086), as the export's land treats them.
#[must_use]
pub fn pit_chains(pit: &PitScene) -> Vec<Vec<RoadSample>> {
    let mut chains = Vec::new();
    let mut run: Vec<RoadSample> = Vec::new();
    // Walk the lane, closing the run at every deck frame.
    for (i, frame) in pit.lane.frames().iter().enumerate() {
        if pit.decks.get(i).copied().unwrap_or(false) {
            chains.extend(finished(&mut run));
        } else {
            run.push(RoadSample::from_frame(frame));
        }
    }
    chains.extend(finished(&mut run));
    chains
}

/// Takes the samples of `run` as a chain if there are enough for a segment, leaving it empty.
fn finished(run: &mut Vec<RoadSample>) -> Option<Vec<RoadSample>> {
    let chain = std::mem::take(run);
    (chain.len() >= MIN_CHAIN_SAMPLES).then_some(chain)
}

/// The land's `seams` as chains of zero-width samples at their own heights: a line the
/// ground meets without a road's width. Plan north is world -z.
#[must_use]
pub fn seam_chains(seams: &[Vec<GroundVertex>]) -> Vec<Vec<RoadSample>> {
    seams
        .iter()
        .filter(|seam| seam.len() >= MIN_CHAIN_SAMPLES)
        .map(|seam| {
            seam.iter()
                .map(|v| RoadSample {
                    position: Vec3::new(v.x, v.height_m, -v.y),
                    half_width_m: 0.0,
                    cross_slope: 0.0,
                    profile: CrossProfile::FLAT,
                    shape: None,
                })
                .collect()
        })
        .collect()
}

impl TerrainSession {
    /// Uses `others` (see [`pit_chains`] and [`seam_chains`]) as the roads besides the main
    /// one that the ground meets. When they differ from the last ones the ground is refitted;
    /// returns the indexes of the tiles whose shown ground changed.
    pub fn set_other_roads(&mut self, others: Vec<Vec<RoadSample>>) -> Vec<usize> {
        // Nothing to do when they are unchanged.
        if self.others == others {
            return Vec::new();
        }
        self.others = others;
        let before = self.shown.clone();
        self.reconform();
        self.changed_tiles(before.as_ref())
    }
}

#[cfg(test)]
mod tests;
