//! The other roads the preview ground meets (T-182): the pit lane's stretches on the ground
//! and the outer edges of the drivable areas, which the export's land meets as well as
//! the main road. Feeding them to the fit makes the preview grade the ground between
//! them and the road as the export does, instead of falling away from the road alone.

use std::collections::HashMap;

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

/// A seam vertex's plan position as exact bits, to find where seams meet end to end.
type VertexKey = (u64, u64);

/// The key of vertex `v`.
fn key(v: &GroundVertex) -> VertexKey {
    (v.x.to_bits(), v.y.to_bits())
}

/// `seams` joined end to end into as few polylines as they make: each seam that starts or
/// ends where another does is chained to it (turned round where needed), and a loop closes
/// by repeating its first vertex. The export's land gives one two-vertex seam per area edge;
/// as separate chains each would cost the fit a road of its own.
#[must_use]
pub fn join_seams(seams: &[Vec<GroundVertex>]) -> Vec<Vec<GroundVertex>> {
    // Step 1: which seams touch each vertex, by their ends.
    let mut at: HashMap<VertexKey, Vec<usize>> = HashMap::new();
    for (i, seam) in seams.iter().enumerate() {
        if let (Some(first), Some(last)) = (seam.first(), seam.last()) {
            at.entry(key(first)).or_default().push(i);
            at.entry(key(last)).or_default().push(i);
        }
    }
    // Step 2: grow each unused seam forwards, then backwards, over unused neighbours.
    let mut used = vec![false; seams.len()];
    let mut joined = Vec::new();
    for start in 0..seams.len() {
        if used[start] || seams[start].is_empty() {
            continue;
        }
        used[start] = true;
        let mut line = seams[start].clone();
        extend(&mut line, seams, &at, &mut used);
        line.reverse();
        extend(&mut line, seams, &at, &mut used);
        // Back in the direction the first seam ran.
        line.reverse();
        joined.push(line);
    }
    joined
}

/// Appends to `line` the unused seams that continue from its last vertex, turning each
/// round if it meets the line with its far end.
fn extend(
    line: &mut Vec<GroundVertex>,
    seams: &[Vec<GroundVertex>],
    at: &HashMap<VertexKey, Vec<usize>>,
    used: &mut [bool],
) {
    while let Some(end) = line.last().map(key) {
        let next = at
            .get(&end)
            .and_then(|list| list.iter().copied().find(|&i| !used[i]));
        let Some(i) = next else {
            return;
        };
        used[i] = true;
        let seam = &seams[i];
        if seam.first().map(key) == Some(end) {
            line.extend(seam.iter().skip(1));
        } else {
            line.extend(seam.iter().rev().skip(1));
        }
    }
}

/// The land's `seams` as chains of zero-width samples at their own heights: a line the
/// ground meets without a road's width. Plan north is world -z. Seams that meet end to end
/// are one chain ([`join_seams`]).
#[must_use]
pub fn seam_chains(seams: &[Vec<GroundVertex>]) -> Vec<Vec<RoadSample>> {
    join_seams(seams)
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
    /// one that the ground meets. When they differ from the last ones, the next
    /// [`TerrainSession::set_road`] refits the ground even for the same road, so an edit
    /// that changes both fits once; call it just before `set_road`.
    pub fn set_other_roads(&mut self, others: Vec<Vec<RoadSample>>) {
        // Nothing to do when they are unchanged.
        if self.others != others {
            self.others = others;
            self.others_stale = true;
        }
    }
}

#[cfg(test)]
mod tests;
