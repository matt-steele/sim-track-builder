//! Blending the natural ground into every seam near it (T-127).
//!
//! A seam is an edge the ground must meet exactly: a road edge, a pit lane outline, a
//! drivable area's boundary. Each seam pulls the ground towards its own height by an
//! *offset* (its height minus the natural ground there), strongest at the seam and
//! fading to nothing over a width that grows with the offset, so a road far above the
//! land gets a gentle embankment instead of a cliff.
//!
//! Taking only the **nearest** seam made the height step wherever the nearest seam
//! changed (across the infield between two roads at different heights). Here every seam
//! in reach contributes, weighted by an inverse power of its distance: the nearest
//! dominates (so the ground still meets it with a clean tangent), the others fade in
//! smoothly, and the result is continuous everywhere.
//!
//! The same [`BlendAccumulator`] serves the export's land mesh and the 3D preview's
//! heightfield, so the two cannot drift apart.

use super::fill::{FADE_SHARE, GapFill, SeamHit};
use super::smoothstep;

/// Ground held at a seam's height beyond it, metres (the design's shoulder).
pub const DEFAULT_SHOULDER_M: f64 = 2.0;
/// Narrowest distance past the shoulder over which the ground returns to its own height,
/// metres (the design's `blendM`).
pub const DEFAULT_BLEND_M: f64 = 20.0;
/// Widest a blend may ever be set to, metres. It bounds the search reach, so a
/// careless setting cannot make a build cost nodes times segments.
pub const MAX_BLEND_LIMIT_M: f64 = 1000.0;
/// Steepest grade the embankment may have, as rise over run (0.6 is about 31 degrees),
/// before the blend is widened to keep within it.
pub const DEFAULT_MAX_SLOPE: f64 = 0.6;
/// Widest an embankment's blend may grow, metres: it bounds how far the land reaches.
pub const DEFAULT_MAX_BLEND_M: f64 = 100.0;
/// A smoothstep's steepest slope as a multiple of its average slope.
const SMOOTHSTEP_PEAK_FACTOR: f64 = 1.5;
/// Distance below which a point counts as on the seam, metres (also stops a division by zero).
const ON_SEAM_M: f64 = 1e-3;
/// Exponent of the inverse-distance weight close to a seam. High, so the nearest seam
/// dominates and the ground meets it cleanly (a low exponent let a road's own
/// neighbouring segment pull a steep road's shoulder off by 10 cm).
pub(super) const SHARP_EXPONENT: i32 = 6;
/// Exponent of the weight far from every seam. With 1, the height between two parallel
/// seams is a straight line from one to the other, the gentlest possible slope; a high
/// exponent would drop most of the height difference over a few metres at the midline.
const SMOOTH_EXPONENT: i32 = 1;
/// Distance past the shoulder of the nearest seam over which the weighting eases from
/// the sharp exponent to the smooth one, metres.
pub(super) const CROSSFADE_M: f64 = 10.0;

/// How the ground blends into the seams near it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlendSpec {
    /// Ground beyond a seam kept at the seam's height, metres.
    pub shoulder_m: f64,
    /// Narrowest distance past the shoulder over which the ground returns to its own height, metres.
    pub blend_m: f64,
    /// Widest that distance may grow to keep the embankment gentle, metres. At or
    /// below `blend_m` (or with a zero `blend_m`) the blend never widens.
    pub max_blend_m: f64,
    /// Steepest embankment grade (rise over run); zero or less turns widening off.
    pub max_slope: f64,
    /// Widest gap between two seams that is graded straight across instead of dipping
    /// towards the natural ground, metres (see [`super::fill`]); zero turns it off.
    pub gap_fill_m: f64,
}

impl BlendSpec {
    /// Whether every number is usable: finite, a non-negative shoulder, a positive blend
    /// and a widest blend and slope within [`MAX_BLEND_LIMIT_M`].
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let finite = [
            self.shoulder_m,
            self.blend_m,
            self.max_blend_m,
            self.max_slope,
            self.gap_fill_m,
        ]
        .iter()
        .all(|v| v.is_finite());
        finite
            && self.shoulder_m >= 0.0
            && self.blend_m > 0.0
            && self.max_blend_m <= MAX_BLEND_LIMIT_M
            && (0.0..=MAX_BLEND_LIMIT_M).contains(&self.gap_fill_m)
    }

    /// A copy with the widest blend and the gap fill capped at [`MAX_BLEND_LIMIT_M`],
    /// for callers that cannot refuse a spec.
    #[must_use]
    pub fn capped(&self) -> Self {
        Self {
            max_blend_m: self.max_blend_m.min(MAX_BLEND_LIMIT_M),
            gap_fill_m: self.gap_fill_m.min(MAX_BLEND_LIMIT_M),
            ..*self
        }
    }

    /// How far past a seam whose heights lie in `seam_m` (low, high) the ground can be
    /// affected, over natural ground within `natural_m` (low, high), metres: its blend,
    /// or the gap fill's width if that is wider.
    #[must_use]
    pub fn reach_for(&self, seam_m: (f64, f64), natural_m: (f64, f64)) -> f64 {
        self.own_reach_for(seam_m, natural_m)
            .max(self.fill_reach_m())
    }

    /// How far past a seam its own fading blend reaches (leaving out the gap fill), for
    /// a seam whose height spans `seam_m` over natural ground spanning `natural_m`, metres.
    #[must_use]
    pub fn own_reach_for(&self, seam_m: (f64, f64), natural_m: (f64, f64)) -> f64 {
        let largest_offset = (seam_m.1 - natural_m.0)
            .abs()
            .max((seam_m.0 - natural_m.1).abs());
        self.shoulder_m + self.width_for(largest_offset)
    }

    /// How far past a seam the gap fill can see it, metres: the fill width and its fade.
    #[must_use]
    pub fn fill_reach_m(&self) -> f64 {
        self.gap_fill_m * (1.0 + FADE_SHARE)
    }

    /// How far past any seam the ground can be affected, metres: the widest reach.
    #[must_use]
    pub fn reach_m(&self) -> f64 {
        (self.shoulder_m + self.blend_m.max(self.max_blend_m)).max(self.fill_reach_m())
    }

    /// The width of the blend for a seam `offset_m` above or below the natural ground:
    /// wide enough that the steepest part of the easing stays within `max_slope`, but
    /// never below `blend_m` or above `max_blend_m`.
    #[must_use]
    pub fn width_for(&self, offset_m: f64) -> f64 {
        if self.blend_m <= 0.0 || self.max_slope <= 0.0 || self.max_blend_m <= self.blend_m {
            return self.blend_m;
        }
        let needed = SMOOTHSTEP_PEAK_FACTOR * offset_m.abs() / self.max_slope;
        needed.clamp(self.blend_m, self.max_blend_m)
    }

    /// How much of its offset a seam `distance_m` away keeps: 1 within the shoulder,
    /// easing to 0 over `width_m`.
    fn strength(&self, distance_m: f64, width_m: f64) -> f64 {
        if width_m > 0.0 {
            1.0 - smoothstep((distance_m - self.shoulder_m) / width_m)
        } else {
            f64::from(u8::from(distance_m <= self.shoulder_m))
        }
    }
}

/// Inverse-distance weighted sums of the seam offsets, for one exponent.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Weighted {
    /// Sum of the seams' weights.
    weight: f64,
    /// Sum of weight times offset.
    offset: f64,
}

impl Weighted {
    /// Adds a seam with `offset_m`, `strength` and `distance_m`, weighted by `exponent`.
    fn add(&mut self, strength: f64, distance_m: f64, offset_m: f64, exponent: i32) {
        let weight = strength / distance_m.powi(exponent);
        self.weight += weight;
        self.offset += weight * offset_m;
    }

    /// The weighted mean offset (call only when `weight` is positive).
    fn mean(&self) -> f64 {
        self.offset / self.weight
    }
}

/// Collects the seams near one ground point and works out its height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlendAccumulator {
    /// Offsets weighted to favour the nearest seam strongly (used beside a seam).
    sharp: Weighted,
    /// Offsets weighted to blend between seams smoothly (used between them).
    smooth: Weighted,
    /// The strongest seam's strength (1 on or within the shoulder of any seam).
    strength: f64,
    /// Distance to the nearest seam that reached the point, metres.
    nearest_m: f64,
    /// The hold of that nearest seam, metres (its own, or the spec's shoulder).
    nearest_shoulder_m: f64,
    /// The offset of a seam the point lies on, which then decides the height outright.
    on_seam: Option<f64>,
    /// The same seams summed for grading straight across a gap between them.
    fill: GapFill,
}

impl Default for BlendAccumulator {
    /// No seams seen yet.
    fn default() -> Self {
        Self {
            sharp: Weighted::default(),
            smooth: Weighted::default(),
            strength: 0.0,
            nearest_m: f64::INFINITY,
            nearest_shoulder_m: 0.0,
            on_seam: None,
            fill: GapFill::default(),
        }
    }
}

impl BlendAccumulator {
    /// Adds a seam segment seen from the point as `hit`, over natural ground of height
    /// `natural_m`. A seam within a millimetre counts as the point being on it, and the
    /// last such seam added wins.
    pub fn add(&mut self, spec: &BlendSpec, hit: &SeamHit, natural_m: f64) {
        // The gap fill sees every seam within its width, whatever its own blend.
        self.add_fill(spec, hit, natural_m);
        self.add_own(spec, hit, natural_m);
    }

    /// Adds seam `hit` to its own fading blend only, leaving the gap fill out (for a
    /// caller that feeds the fill a coarser copy of the seams; see [`Self::add_fill`]).
    pub fn add_own(&mut self, spec: &BlendSpec, hit: &SeamHit, natural_m: f64) {
        let (distance_m, offset) = (hit.distance_m, hit.height_m - natural_m);
        if distance_m <= ON_SEAM_M {
            self.on_seam = Some(offset);
            return;
        }
        // A seam with its own shape carries the road's cross slope outward along the tangent
        // over its hold, so the land keeps the road's own angle before falling off (T-228).
        let offset = hit
            .shape
            .map_or(offset, |s| offset + hit.slope * distance_m.min(s.hold_m));
        // A seam with its own shape holds and falls off exactly as that says (T-228).
        let (strength, shoulder_m) = hit.shape.map_or_else(
            || {
                (
                    spec.strength(distance_m, spec.width_for(offset)),
                    spec.shoulder_m,
                )
            },
            |shape| (shape.strength(distance_m), shape.hold_m),
        );
        if strength <= 0.0 {
            return;
        }
        self.sharp.add(strength, distance_m, offset, SHARP_EXPONENT);
        self.smooth
            .add(strength, distance_m, offset, SMOOTH_EXPONENT);
        self.strength = self.strength.max(strength);
        if distance_m < self.nearest_m {
            (self.nearest_m, self.nearest_shoulder_m) = (distance_m, shoulder_m);
        }
    }

    /// Adds seam `hit` to the gap fill only (a point on the seam is left to
    /// [`Self::add_own`], which takes the seam's height outright there).
    pub fn add_fill(&mut self, spec: &BlendSpec, hit: &SeamHit, natural_m: f64) {
        if hit.distance_m > ON_SEAM_M {
            self.fill
                .add(spec.gap_fill_m, hit, hit.height_m - natural_m);
        }
    }

    /// The ground's height at the point, given the blend `spec` the seams were added
    /// with and its natural height: the natural height moved by the blended offset
    /// (graded straight across where the point lies in a narrow gap between seams), or
    /// unchanged if no seam reached it.
    #[must_use]
    pub fn height(&self, spec: &BlendSpec, natural_m: f64) -> f64 {
        if let Some(offset) = self.on_seam {
            return natural_m + offset;
        }
        let faded = self.faded_offset();
        let share = self.fill.share(spec.gap_fill_m);
        if share <= 0.0 {
            return natural_m + faded;
        }
        natural_m + faded * (1.0 - share) + self.fill.offset(spec.shoulder_m) * share
    }

    /// The offset each seam's own fading blend gives (no gap fill), metres.
    fn faded_offset(&self) -> f64 {
        if self.sharp.weight <= 0.0 {
            return 0.0;
        }
        // Sharp weighting beside the nearest seam, easing to the smooth one past it.
        let ease = smoothstep((self.nearest_m - self.nearest_shoulder_m) / CROSSFADE_M);
        let offset = self.sharp.mean() * (1.0 - ease) + self.smooth.mean() * ease;
        self.strength * offset
    }
}

#[cfg(test)]
mod gap_tests;
#[cfg(test)]
mod shape_tests;
#[cfg(test)]
mod tests;
