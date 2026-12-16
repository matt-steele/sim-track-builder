//! The heights of a pit lane that crosses the track (T-086): level over each crossing,
//! its [`clearance`](crate::pit::Crossing::clearance_m) above the highest road surface
//! under it, with an eased ramp either side down to the ground. A ramp never reaches
//! into the merge's stretch beside the road or over the pit body; where it has less
//! room than it needs it is steeper, but such a lane is refused at export (the shape
//! warns, and `PitExportError::NoRoomToCross`) and not drawn in the 3D preview.

use crate::pit::{Crossing, ramp_length_m};
use crate::terrain::smoothstep;

/// The lane's height at each sample, metres: `ground` (the ground's height under each
/// sample), raised over each of `crossings` and its ramps. `along` is each sample's
/// distance along the lane and `top` the highest road surface under it.
pub(super) fn crossing_heights(
    along: &[f64],
    ground: &[f64],
    top: &[f64],
    crossings: &[Crossing],
) -> Vec<f64> {
    let mut heights = ground.to_vec();
    // A crossing that runs into a stretch held at grade cannot be raised.
    for c in crossings.iter().filter(|c| c.clear_of_ends()) {
        // Step 1: a level deck its clearance over the highest road surface under it.
        let deck = (c.first..=c.last)
            .map(|i| top[i])
            .fold(f64::NEG_INFINITY, f64::max)
            + c.clearance_m;
        for h in &mut heights[c.first..=c.last] {
            *h = h.max(deck);
        }
        // Step 2: a ramp off each end of the deck towards the lane's ends.
        let lane = Lane { along, ground };
        lane.ramp(&mut heights, deck, c.first, c.grade_before);
        lane.ramp(&mut heights, deck, c.last, c.grade_after);
    }
    heights
}

/// The lane's samples as the ramps read them.
struct Lane<'a> {
    /// Each sample's distance along the lane, metres.
    along: &'a [f64],
    /// The ground's height under each sample, metres.
    ground: &'a [f64],
}

impl Lane<'_> {
    /// Raises `heights` on a ramp from the deck's end sample `from` (at `deck` metres)
    /// towards sample `limit`, which stays at grade: down to the ground at its foot a
    /// ramp's length away, or at `limit` when that is nearer.
    fn ramp(&self, heights: &mut [f64], deck: f64, from: usize, limit: usize) {
        // Step 1: the ramp's length, cut short by the room it has.
        let room = (self.along[from] - self.along[limit]).abs();
        let length = ramp_length_m(deck - self.ground[from]).min(room);
        if length <= 0.0 {
            return;
        }
        // Step 2: the samples from the deck's end to the foot, nearest first.
        let towards: Vec<usize> = if limit < from {
            (limit..from).rev().collect()
        } else {
            (from + 1..=limit).collect()
        };
        let distance = |i: usize| (self.along[i] - self.along[from]).abs();
        let foot = towards
            .iter()
            .copied()
            .find(|&i| distance(i) >= length)
            .unwrap_or(limit);
        // Step 3: eased from the deck down to the ground at the foot.
        let base = self.ground[foot];
        for &i in towards.iter().take_while(|&&i| i != foot) {
            let height = base + (deck - base) * (1.0 - smoothstep(distance(i) / length));
            heights[i] = heights[i].max(height);
        }
    }
}

#[cfg(test)]
mod tests;
