//! The pit lane in the scene (T-039): its road, as `PIT` meshes AC treats as pit
//! lane, and where each pit box's car parks. The pit lane module builds it from the
//! editor's lane; the scene only meshes and places it.

use crate::pit::PitPaint;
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
}
