//! The pit lane in the scene (T-039): its road, as `PIT` meshes AC treats as pit
//! lane, and where each pit box's car parks. The pit lane module builds it from the
//! editor's lane; the scene only meshes and places it.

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
}

impl PitScene {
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
