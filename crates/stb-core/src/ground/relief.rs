//! Generated relief (T-042): rolling natural ground made from a few numbers instead of
//! placed points. It is fractal gradient noise ([`noise`]): a first layer of hills the
//! size of [`Relief::feature_m`], then layers half as wide each time, each one
//! [`Relief::roughness`] as tall as the one before, down to a few land grid cells.
//!
//! The relief is part of the natural ground ([`Landform`](super::Landform)), added to
//! the flat plane, the terrain points and the curves, so it never moves the road: the
//! land meets the road and the areas with the track's falloff settings as before. It
//! is worked out from world positions and the seed alone, so the 3D preview and the
//! export see the same hills and a saved track rebuilds them exactly.

mod noise;

use serde::{Deserialize, Serialize};

pub use noise::{NOISE_PEAK, corner_gradient, corner_hash, fade, gradient_noise};

/// Lowest relief height the editor offers, metres (flat).
pub const MIN_RELIEF_HEIGHT_M: f64 = 0.0;
/// Highest relief height the editor offers, metres, from the lowest hollow to the
/// highest hill: hill country, not mountains.
pub const MAX_RELIEF_HEIGHT_M: f64 = 120.0;
/// Narrowest hills the editor offers, metres (the first layer's wavelength).
pub const MIN_FEATURE_M: f64 = 50.0;
/// Widest hills the editor offers, metres.
pub const MAX_FEATURE_M: f64 = 3000.0;
/// Smoothest relief the editor offers: no layers after the first.
pub const MIN_ROUGHNESS: f64 = 0.0;
/// Roughest relief the editor offers: each layer 0.8 times as tall as the one before.
pub const MAX_ROUGHNESS: f64 = 0.8;
/// Largest seed the editor offers (keeps it exact in `GDScript` and JSON).
pub const MAX_SEED: u32 = 999_999;
/// Default relief height, metres: gentle rolling country.
pub const DEFAULT_RELIEF_HEIGHT_M: f64 = 12.0;
/// Default hill size, metres.
pub const DEFAULT_FEATURE_M: f64 = 400.0;
/// Default roughness: each layer half as tall as the one before.
pub const DEFAULT_ROUGHNESS: f64 = 0.5;
/// Default seed.
pub const DEFAULT_SEED: u32 = 1;
/// Smallest wavelength a layer may have, metres: two land grid cells, the finest
/// detail the land's 4 m grid can draw.
pub const MIN_DETAIL_M: f64 = 8.0;
/// Most layers summed, which bounds the cost of each height.
pub const MAX_OCTAVES: u32 = 6;
/// Each layer's wavelength over the next one's.
const LACUNARITY: f64 = 2.0;
/// The share of [`NOISE_PEAK`] the summed layers reach in practice: the largest of a
/// few hundred thousand samples of the default settings is about 0.44, so scaling by
/// 0.5 makes [`Relief::height_m`] close to the hills' real rise and fall.
const TYPICAL_PEAK: f64 = 0.5;
/// Cosine and sine of the turn between one layer's lattice and the next (0.6 rad), so
/// the layers' grids never line up into visible rows. Written out rather than computed,
/// so every machine uses the same bits.
const OCTAVE_TURN_COS: f64 = 0.825_335_614_909_678_3;
/// See [`OCTAVE_TURN_COS`].
const OCTAVE_TURN_SIN: f64 = 0.564_642_473_395_035_4;
/// Seed step from one layer to the next: past every seed the editor offers, so two
/// seeds never share a layer.
const LAYER_SEED_STRIDE: u32 = 1_000_000;
/// Steepest relief the editor offers, as [`Relief::steepness`]. The steepest 4 m step
/// measured is about 1.2 times the steepness, so this keeps every setting under about
/// a 0.75 grade, below the 1:1 the land's banks may reach.
pub const MAX_RELIEF_STEEPNESS: f64 = 0.6;

/// Rolling relief settings. Field names are camelCase in a save (`terrainRelief`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Relief {
    /// Picks one of many different landscapes with the same settings.
    pub seed: u32,
    /// About how far the ground rises and falls from the lowest hollow to the highest
    /// hill, metres; a rare spot may reach a little further ([`Relief::bound_m`]).
    pub height_m: f64,
    /// Width of the largest hills, metres.
    pub feature_m: f64,
    /// How tall each finer layer of bumps is compared with the one before (0 to 0.8).
    pub roughness: f64,
}

impl Default for Relief {
    /// Gentle rolling country: 12 m of relief in 400 m hills, half-height layers.
    fn default() -> Self {
        Self {
            seed: DEFAULT_SEED,
            height_m: DEFAULT_RELIEF_HEIGHT_M,
            feature_m: DEFAULT_FEATURE_M,
            roughness: DEFAULT_ROUGHNESS,
        }
    }
}

impl Relief {
    /// Checks every value is within the editor's ranges (which also refuses NaN).
    ///
    /// # Errors
    /// A message naming the first value out of range.
    pub fn check(&self) -> Result<(), String> {
        // Range tests fail for NaN too.
        if self.seed > MAX_SEED {
            return Err(format!("the seed must be between 0 and {MAX_SEED}"));
        }
        if !(MIN_RELIEF_HEIGHT_M..=MAX_RELIEF_HEIGHT_M).contains(&self.height_m) {
            return Err(format!(
                "the relief height must be between {MIN_RELIEF_HEIGHT_M} m and {MAX_RELIEF_HEIGHT_M} m"
            ));
        }
        if !(MIN_FEATURE_M..=MAX_FEATURE_M).contains(&self.feature_m) {
            return Err(format!(
                "the hill size must be between {MIN_FEATURE_M} m and {MAX_FEATURE_M} m"
            ));
        }
        if !(MIN_ROUGHNESS..=MAX_ROUGHNESS).contains(&self.roughness) {
            return Err(format!(
                "the roughness must be between {MIN_ROUGHNESS} and {MAX_ROUGHNESS}"
            ));
        }
        // Each value is usable alone; together they must not make cliffs.
        if self.steepness() > MAX_RELIEF_STEEPNESS {
            return Err(
                "these hills are too steep: lower the height or roughness, or widen the hills"
                    .to_owned(),
            );
        }
        Ok(())
    }

    /// How many layers are summed: halving the wavelength from the hill size until it
    /// would drop under [`MIN_DETAIL_M`], at most [`MAX_OCTAVES`], at least one.
    #[must_use]
    pub fn octaves(&self) -> u32 {
        // Count the halvings that stay at or above the finest detail.
        let mut count = 1;
        let mut wavelength = self.feature_m / LACUNARITY;
        while count < MAX_OCTAVES && wavelength >= MIN_DETAIL_M {
            count += 1;
            wavelength /= LACUNARITY;
        }
        count
    }

    /// A measure of how steep the relief is: the height over each layer's wavelength,
    /// averaged by the layers' shares of the height. Finer layers count for more, since
    /// the same height over a shorter wavelength is a steeper slope.
    #[must_use]
    pub fn steepness(&self) -> f64 {
        // Sum each layer's share of the height and its share times its frequency.
        let (mut weighted, mut total, mut amplitude, mut scale) = (0.0, 0.0, 1.0, 1.0);
        for _ in 0..self.octaves() {
            weighted += amplitude * scale;
            total += amplitude;
            amplitude *= self.roughness;
            scale *= LACUNARITY;
        }
        self.height_m * weighted / (total * self.feature_m)
    }

    /// The most the relief can ever rise above (or, negated, fall below) the plane,
    /// metres: every layer at its peak at once, which real hills never quite reach.
    #[must_use]
    pub fn bound_m(&self) -> f64 {
        self.height_m / 2.0 * NOISE_PEAK / TYPICAL_PEAK
    }

    /// The relief's height at plan point `p` (east, north), metres: within
    /// ±[`Self::bound_m`], smooth, and the same for the same settings everywhere.
    #[must_use]
    pub fn height_at(&self, p: (f64, f64)) -> f64 {
        // Step 1: sum the layers, each finer, turned and shorter than the one before,
        // each with its own seed so they do not repeat one another.
        let (mut sum, mut amplitude, mut total) = (0.0, 1.0, 0.0);
        let mut frequency = 1.0 / self.feature_m;
        let (sin, cos) = (OCTAVE_TURN_SIN, OCTAVE_TURN_COS);
        let (mut x, mut y) = p;
        for layer in 0..self.octaves() {
            // A layer with no height adds nothing, nor will the finer ones.
            if amplitude <= 0.0 {
                break;
            }
            let seed = self
                .seed
                .wrapping_add(layer.wrapping_mul(LAYER_SEED_STRIDE));
            sum += amplitude * gradient_noise(x * frequency, y * frequency, seed);
            total += amplitude;
            amplitude *= self.roughness;
            frequency *= LACUNARITY;
            (x, y) = (x * cos - y * sin, x * sin + y * cos);
        }
        // Step 2: scale so the usual highest hill is half the height over the plane.
        sum / (total * TYPICAL_PEAK) * self.height_m / 2.0
    }
}

#[cfg(test)]
mod tests;
