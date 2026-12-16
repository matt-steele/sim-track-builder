//! Grading the ground evenly across a gap between two nearby seams (gap fill, T-164).
//!
//! On its own, each seam's pull fades back to the natural ground (see
//! [`super::BlendSpec`]). Where two stretches of road run close together, as at a
//! hairpin, both pulls had faded half-way across, so the ground between them sank
//! towards the natural ground: a trough between two raised roads.
//!
//! The gap fill finds how wide a gap the point sits in: for each of
//! [`DIRECTIONS`] compass directions, the distance to the nearest seam that way
//! which *faces* the point (the point lies square to it, not off along its length);
//! the gap is the narrowest sum of a direction and its opposite. Beside a single
//! road nothing lies the other way, so the gap is endless and nothing changes. (A
//! long straight road also lies east and west of a point beside it, but end-on, so
//! those parts do not face the point and make no gap.)
//! Where the gap is at most the fill width, the ground is graded from one seam's
//! height to the other's with no fade at all, easing back to the ordinary blend
//! over the next half of the width (wide, so where a sharp corner's two sides open
//! out the ground falls away no steeper than an embankment).
//!
//! The graded height weights each seam by its (clamped) length over its distance
//! squared, which for two parallel straight seams is a straight line from one to
//! the other. Every part is continuous, so the height has no steps.

use std::f64::consts::PI;

use super::blend::{CROSSFADE_M, SHARP_EXPONENT};
use super::shape::SeamShape;
use super::smoothstep;

/// Widest gap between two seams that is graded straight across by default, metres.
/// With the fade past it, gaps up to about 60 m (Laguna Seca's hairpins and esses)
/// are graded almost fully.
pub const DEFAULT_GAP_FILL_M: f64 = 50.0;
/// Compass directions the gap is measured in (an even number, so each has an opposite).
pub const DIRECTIONS: usize = 8;
/// Share of the fill width past it over which the grading fades out, and seams
/// still count. It also widens how far a seam reaches (75 m at the default width).
pub const FADE_SHARE: f64 = 0.5;
/// A full turn in diamond angle units (see [`diamond_angle`]).
const TURN: f64 = 4.0;
/// Angle either side of a direction within which a seam counts fully, in diamond
/// units (about 25 degrees): over half the step between directions (0.5), so every
/// seam counts fully in some direction.
const FULL_ANGLE: f64 = 0.27;
/// Angle either side of a direction beyond which a seam does not count, in diamond
/// units (about 50 degrees): under one and a half steps, so only the nearest
/// direction and its two neighbours need testing.
const CONE_ANGLE: f64 = 0.6;
/// Facing (sine of the angle between the seam and the way to it) below which a seam
/// is seen end-on and marks no direction: about 35 degrees off square.
const FACING_LOW: f64 = 0.57;
/// Facing from which a seam counts fully: about 20 degrees off square.
const FACING_HIGH: f64 = 0.94;

/// One seam segment as seen from a ground point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeamHit {
    /// Plan distance to the seam's closest point, metres.
    pub distance_m: f64,
    /// The seam's height at that point, metres.
    pub height_m: f64,
    /// Unit plan vector from the ground point towards that point (zero when on it).
    pub toward: (f64, f64),
    /// Plan length of the seam segment, metres.
    pub length_m: f64,
    /// How squarely the seam faces the point: the sine of the angle between the
    /// segment and `toward`, 1 when the point is square to it and 0 when end-on
    /// (see [`facing`]).
    pub facing: f64,
    /// The hold and falloff of the surface this seam is the edge of, when the road was
    /// fitted to the terrain (T-228); `None` keeps the blend's own shoulder and width.
    pub shape: Option<SeamShape>,
    /// The rise per metre outward from the seam (the road's cross slope at its edge), which the
    /// land holds for the shape's hold distance (T-228). Zero where the seam has none.
    pub slope: f64,
}

/// How squarely a seam segment running along `(dx, dy)` faces a point that lies
/// towards the unit vector `toward`: the sine of the angle between them (1 for a
/// segment of no length, which has no "end-on").
#[must_use]
pub fn facing((dx, dy): (f64, f64), toward: (f64, f64)) -> f64 {
    let length = dx.hypot(dy);
    if length > 0.0 {
        ((dx * toward.1 - dy * toward.0) / length).abs()
    } else {
        1.0
    }
}

/// The seams near one ground point, summed for grading across a gap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct GapFill {
    /// Sum of the seams' grading weights.
    weight: f64,
    /// Sum of weight times offset.
    offset: f64,
    /// Per compass direction, the distance to the nearest seam that way, metres
    /// (stretched where the seam lies off the direction).
    reach: [f32; DIRECTIONS],
    /// Sum of the sharp (beside a seam) weights.
    sharp_weight: f64,
    /// Sum of sharp weight times offset.
    sharp_offset: f64,
    /// Distance to the nearest seam added, metres.
    nearest_m: f64,
}

impl Default for GapFill {
    /// No seams seen yet.
    fn default() -> Self {
        Self {
            weight: 0.0,
            offset: 0.0,
            reach: [f32::INFINITY; DIRECTIONS],
            sharp_weight: 0.0,
            sharp_offset: 0.0,
            nearest_m: f64::INFINITY,
        }
    }
}

/// The direction of the unit vector `(x, y)` as a "diamond angle": 0 to 4 round the
/// turn, monotone and continuous like an angle, with no trigonometry (it runs once per
/// seam per ground point). Opposite vectors are exactly 2 apart.
fn diamond_angle((x, y): (f64, f64)) -> f64 {
    // Each quadrant maps linearly along the diamond |x| + |y| = 1.
    let sum = x.abs() + y.abs();
    if sum <= 0.0 {
        return 0.0;
    }
    match (x >= 0.0, y >= 0.0) {
        (true, true) => y / sum,
        (false, true) => 1.0 - x / sum,
        (false, false) => 2.0 - y / sum,
        (true, false) => 3.0 + x / sum,
    }
}

/// How much a seam whose direction is `angle` (diamond units) off a compass direction
/// counts there: 1 within [`FULL_ANGLE`], easing to 0 at [`CONE_ANGLE`].
fn cone(angle: f64) -> f64 {
    smoothstep((CONE_ANGLE - angle.abs()) / (CONE_ANGLE - FULL_ANGLE))
}

impl GapFill {
    /// Adds a seam `hit` whose height is `offset_m` above the natural ground, for a
    /// fill width of `width_m` (zero or less turns the fill off). Call only for a
    /// point off the seam (a positive distance).
    pub(super) fn add(&mut self, width_m: f64, hit: &SeamHit, offset_m: f64) {
        // Seams past the fill width fade out; nothing beyond its fade counts.
        if width_m <= 0.0 {
            return;
        }
        let distance = hit.distance_m;
        let support = 1.0 - smoothstep((distance - width_m) / (FADE_SHARE * width_m));
        if support <= 0.0 {
            return;
        }
        // The seam is the nearest so far in each direction it lies close to.
        self.mark_directions(hit);
        // A long segment close by counts at most as much as a whole straight line would.
        let length = hit.length_m.min(PI * distance);
        let weight = support * length / (distance * distance);
        self.weight += weight;
        self.offset += weight * offset_m;
        let sharp = support / distance.powi(SHARP_EXPONENT);
        self.sharp_weight += sharp;
        self.sharp_offset += sharp * offset_m;
        self.nearest_m = self.nearest_m.min(distance);
    }

    /// Records `hit` in the compass directions within [`CONE_ANGLE`] of its direction,
    /// its distance stretched by how far off each direction it lies and by how
    /// end-on it is seen (an end-on seam marks none).
    fn mark_directions(&mut self, hit: &SeamHit) {
        let square = smoothstep((hit.facing - FACING_LOW) / (FACING_HIGH - FACING_LOW));
        if square <= 0.0 {
            return;
        }
        let step = TURN / DIRECTIONS as f64;
        let angle = diamond_angle(hit.toward);
        let centre = (angle / step).round() as i64;
        for k in centre - 1..=centre + 1 {
            let slot = &mut self.reach[k.rem_euclid(DIRECTIONS as i64) as usize];
            // A seam no nearer than the direction's nearest cannot change it.
            if hit.distance_m >= f64::from(*slot) {
                continue;
            }
            let weight = square * cone(angle - k as f64 * step);
            if weight > 0.0 {
                // Single precision halves the memory per ground point; a gap needs no finer.
                *slot = slot.min((hit.distance_m / weight) as f32);
            }
        }
    }

    /// The narrowest gap the point sits in, metres: the least sum of the seam
    /// distances in a direction and its opposite (endless beside a single road).
    pub(super) fn gap_m(&self) -> f64 {
        let half = DIRECTIONS / 2;
        (0..half)
            .map(|k| f64::from(self.reach[k]) + f64::from(self.reach[k + half]))
            .fold(f64::INFINITY, f64::min)
    }

    /// How much of the point's height the gap fill decides, 0 to 1: 1 in a gap up to
    /// `width_m` wide, easing to 0 over the next [`FADE_SHARE`] of it.
    pub(super) fn share(&self, width_m: f64) -> f64 {
        // No seams, or none with any length: nothing to grade.
        if width_m <= 0.0 || self.weight <= 0.0 {
            return 0.0;
        }
        1.0 - smoothstep((self.gap_m() - width_m) / (FADE_SHARE * width_m))
    }

    /// The graded offset: the nearest seam's within `shoulder_m` of it, easing to the
    /// weighted grade across the gap (call only when [`Self::share`] is positive).
    pub(super) fn offset(&self, shoulder_m: f64) -> f64 {
        let ease = smoothstep((self.nearest_m - shoulder_m) / CROSSFADE_M);
        let sharp = self.sharp_offset / self.sharp_weight;
        sharp * (1.0 - ease) + self.offset / self.weight * ease
    }
}

#[cfg(test)]
mod tests;
