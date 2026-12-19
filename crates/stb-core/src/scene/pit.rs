//! The pit lane in the scene (T-039): its road, as `PIT` meshes AC treats as pit
//! lane, and where each pit box's car parks. The pit lane module builds it from the
//! editor's lane; the scene only meshes and places it.

use super::Surface;
use super::build::road_strips;
use crate::ground::{GroundVertex, open_road_rings, open_road_seams};
use crate::pit::{PitPaint, PitStructure};
use crate::track::{Centreline, Frame};

/// A pit lane ready for the scene.
#[derive(Debug, Clone, PartialEq)]
pub struct PitScene {
    /// The lane's open centreline in world space, entry merge to exit merge.
    pub lane: Centreline,
    /// Where each box's car parks, facing along the lane, in box order.
    pub boxes: Vec<Frame>,
    /// The painted lane lines and box outlines, as visual-only meshes (T-136).
    pub paint: PitPaint,
    /// Per lane frame, whether it is on a bridge deck over the track (T-086): the
    /// land passes under it rather than meeting its edges. Empty when nothing is.
    pub decks: Vec<bool>,
    /// The bridges' slab, parapets, abutments and piers (T-220); empty when the lane
    /// crosses nothing.
    pub structure: PitStructure,
    /// The first and last lane frame (indices) of the speed-limited stretch. Only that
    /// stretch is `PIT` road, which is what AC's pit limiter follows, so the limit ends at
    /// the pit exit line rather than where the lane merges back. `None` limits the
    /// whole lane.
    pub limiter: Option<(usize, usize)>,
}

impl PitScene {
    /// The lane cut into its stretches, each with the surface it is built from, and how
    /// far along the lane it starts, metres. Neighbouring stretches share a frame,
    /// so the road has no gap; the stretch between the limiter's ends is `PIT`, the rest
    /// ordinary road. Each stretch's frames count their distance from its own start.
    #[must_use]
    pub fn stretches(&self) -> Vec<(Surface, Centreline, f64)> {
        let frames = self.lane.frames();
        let last = frames.len().saturating_sub(1);
        // Step 1: the limiter's ends, held to the lane; no limiter limits it all.
        let (from, to) = self
            .limiter
            .map_or((0, last), |(a, b)| (a.min(last), b.min(last)));
        // Step 2: the three cuts, each keeping the frames from its start to its end inclusive.
        [
            (Surface::Road, 0, from),
            (Surface::Pit, from, to.max(from)),
            (Surface::Road, to.max(from), last),
        ]
        .into_iter()
        .filter_map(|(surface, a, b)| {
            let base = frames[a].distance;
            let cut: Vec<Frame> = frames[a..=b]
                .iter()
                .map(|f| Frame {
                    distance: f.distance - base,
                    ..*f
                })
                .collect();
            Centreline::open(cut).ok().map(|line| (surface, line, base))
        })
        .collect()
    }

    /// The rings round the lane's stretches on the ground, as the land holds them: what
    /// the drivable areas are cut out of (T-212).
    #[must_use]
    pub fn ground_rings(&self) -> Vec<Vec<GroundVertex>> {
        open_road_rings(&self.lane, road_strips(self.lane.frames()), &self.decks)
    }

    /// [`Self::ground_rings`] of `pit`, none when there is no pit lane.
    #[must_use]
    pub fn rings_of(pit: Option<&Self>) -> Vec<Vec<GroundVertex>> {
        pit.map_or_else(Vec::new, Self::ground_rings)
    }

    /// The seams along those stretches: the edges the land and the areas share (T-212).
    #[must_use]
    pub fn ground_seams(&self) -> Vec<Vec<GroundVertex>> {
        open_road_seams(&self.lane, road_strips(self.lane.frames()), &self.decks)
    }
}

#[cfg(test)]
mod tests;
