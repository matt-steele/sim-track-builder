//! Moving a pit lane to the other side of the track in one go (T-155): the body, the
//! merges that were on its side, and the boxes, so changing "Side of the track" never
//! leaves an entry or exit behind across the road.

use super::spec::{PitLaneSpec, Side};

impl PitLaneSpec {
    /// This lane with its body on `side`. A merge on the body's old side, and boxes on
    /// that side of the lane (away from the track), go with it; a merge the user set to
    /// cross the track stays where it is.
    #[must_use]
    pub fn with_body_side(&self, side: Side) -> Self {
        let mut next = self.clone();
        let old = self.anchor.at.side;
        next.anchor.at.side = side;
        // Step 1: whatever sat on the body's old side follows it.
        for at in [&mut next.entry.at, &mut next.exit.at] {
            if at.side == old {
                at.side = side;
            }
        }
        // Step 2: boxes away from the track stay away from it.
        if next.boxes.side == old {
            next.boxes.side = side;
        }
        next
    }
}

#[cfg(test)]
mod tests;
